use crate::protocol::McpError;
use crate::server::McpServer;
use crate::store_access::{doc_key, unsupported};
use crate::validation::validate_collection_name;
use contextra::ExpectedVersion;
use serde_json::{json, Value};

impl McpServer {
    /// Handler für `contextra_create_collection` — Erstellt eine neue Collection.
    pub(crate) async fn handle_create_collection(&self, args: &Value) -> Result<Value, McpError> {
        let name = match args.get("collection").or_else(|| args.get("name")) {
            Some(col_val) => {
                let s = col_val.as_str().ok_or_else(|| {
                    McpError::invalid_params("Invalid params: 'collection' must be a string")
                })?;
                if s.trim().is_empty() {
                    return Err(McpError::invalid_params("collection name cannot be empty"));
                }
                validate_collection_name(s)?;
                s
            }
            None => {
                return Err(McpError::invalid_params(
                    "missing required field 'collection' or 'name'",
                ));
            }
        };

        let auto_extraction = match args.get("auto_extraction") {
            Some(ae_val) => {
                let ae_str = ae_val.as_str().ok_or_else(|| {
                    McpError::invalid_params(
                        "Invalid params: 'auto_extraction' must be a string ('enabled' or 'disabled')",
                    )
                })?;
                match ae_str.to_lowercase().as_str() {
                    "enabled" => "enabled",
                    "disabled" => "disabled",
                    invalid => {
                        return Err(McpError::invalid_params(format!(
                            "Invalid auto_extraction '{invalid}'. Valid options are: 'enabled', 'disabled'"
                        )));
                    }
                }
            }
            None => "disabled",
        };

        // Legt die Collection an (oder öffnet sie) und bindet die Dimension des Embedders.
        let _col = self.open_or_create_collection(name).await?;

        Ok(json!({
            "ok": true,
            "collection": name,
            "auto_extraction": auto_extraction
        }))
    }

    /// Handler für `contextra_drop_collection` — Entfernt eine gesamte Collection.
    pub(crate) async fn handle_drop_collection(&self, args: &Value) -> Result<Value, McpError> {
        let col_name = match args.get("collection").or_else(|| args.get("name")) {
            Some(col_val) => {
                let s = col_val.as_str().ok_or_else(|| {
                    McpError::invalid_params("Invalid params: 'collection' must be a string")
                })?;
                if s.trim().is_empty() {
                    return Err(McpError::invalid_params("collection cannot be empty"));
                }
                validate_collection_name(s)?;
                s
            }
            None => {
                return Err(McpError::invalid_params(
                    "missing required field 'collection'",
                ));
            }
        };

        let confirm = match args.get("confirm") {
            Some(Value::Bool(b)) => *b,
            _ => false,
        };
        if !confirm {
            return Err(McpError::invalid_params(
                "confirm parameter must be explicitly set to true for contextra_drop_collection",
            ));
        }

        // Tenant-Herkunft wie bei `delete` prüfen: nur der Server-Tenant zählt.
        let _tenant_id = self
            .tenant_id
            .ok_or_else(|| McpError::invalid_params("tenant_id not configured on server"))?;

        Err(McpError::from(unsupported(
            "mcp.drop_collection",
            &format!("die Engine kann Collection '{col_name}' noch nicht entfernen (FA-01)"),
        )))
    }

    /// Handler für `contextra_delete` — Löscht ein Einzel-Dokument.
    pub(crate) async fn handle_delete(&self, args: &Value) -> Result<Value, McpError> {
        let col_name = if let Some(col_val) = args.get("collection") {
            let s = col_val.as_str().ok_or_else(|| {
                McpError::invalid_params("Invalid params: 'collection' must be a string")
            })?;
            if s.trim().is_empty() {
                "default"
            } else {
                validate_collection_name(s)?;
                s
            }
        } else {
            "default"
        };

        let id = match args.get("id") {
            Some(v) => {
                let s = v.as_str().ok_or_else(|| {
                    McpError::invalid_params("Invalid params: 'id' must be a string")
                })?;
                if s.trim().is_empty() {
                    return Err(McpError::invalid_params("id cannot be empty"));
                }
                if s.len() > 256 {
                    return Err(McpError::invalid_params(
                        "id length exceeds limit: max 256 chars",
                    ));
                }
                s
            }
            None => {
                return Err(McpError::invalid_params("missing required field 'id'"));
            }
        };

        let _tenant_id = self
            .tenant_id
            .ok_or_else(|| McpError::invalid_params("tenant_id not configured on server"))?;

        // Idempotent: ein fehlendes Dokument meldet `deleted: false` statt eines Fehlers.
        let (deleted, derived) = match self.find_collection(col_name).await? {
            None => (false, 0),
            Some(col) => {
                let key = doc_key(id)?;
                // Ausblenden ist umkehrbar und wird nicht abgewiesen; Ableitungen, die den
                // Inhalt weiter ausliefern, nennt die Antwort.
                let derived = col
                    .derived_documents(&key, false)
                    .await
                    .map_err(McpError::from)?
                    .len();
                match col.delete(&key, ExpectedVersion::Any).await {
                    Ok(_) => (true, derived),
                    Err(contextra::ContextraError::NotFound(_)) => (false, derived),
                    Err(e) => return Err(McpError::from(e)),
                }
            }
        };

        Ok(json!({
            "ok": true,
            "deleted": deleted,
            // `delete` blendet nur aus: Die Bytes bleiben bis zu `contextra_erase` liegen.
            "stage": deleted.then_some("retired"),
            "derived_documents": derived,
            "collection": col_name,
            "id": id,
        }))
    }
}
