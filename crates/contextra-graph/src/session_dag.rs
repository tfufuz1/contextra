//! Session-DAG: Verzweigungsbaum von Agentenschritten (Gruppe 08, EPAG; wiederhergestellt aus
//! `ba8a1832b`, `restore/quarantine/08-scratchpad`).
//!
//! Reines, deterministisches Datenmodell ohne Sperren und ohne eigene Persistenz: alle
//! Mutationen laufen über `&mut self`, Knoten liegen in einer `BTreeMap`. Für die Ablage
//! liefern [`encode_node_put`] und [`encode_node_delete`] nur [`GraphKvOp`] unter dem
//! Präfix `__graph:session_dag:`; geschrieben wird ausschließlich über den Commit des
//! Aufrufers (`CommitApplier`-Naht). `STORE_FORMAT`, `MFW5` und `CSG2` bleiben unberührt.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use contextra_types::TxId;

use crate::csr::GraphKvOp;

/// Schlüsselpräfix der Session-DAG-Datensätze.
pub const SESSION_DAG_PREFIX: &[u8] = b"__graph:session_dag:";
/// Obergrenze je Textfeld in Bytes.
pub const MAX_DAG_STRING_BYTES: usize = 10 * 1024 * 1024;
/// Obergrenze der Pfadtiefe.
pub const MAX_DAG_TRAVERSAL_DEPTH: usize = 10_000;

/// Knotenkennung.
pub type NodeIdx = u64;

/// Fehler der Session-DAG-Operationen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionDagError {
    /// Knoten nicht vorhanden.
    NodeNotFound(NodeIdx),
    /// Textfeld überschreitet [`MAX_DAG_STRING_BYTES`].
    FieldTooLarge(&'static str),
    /// Pfad tiefer als [`MAX_DAG_TRAVERSAL_DEPTH`] oder zyklisch.
    PathTooDeep,
}

impl fmt::Display for SessionDagError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NodeNotFound(n) => write!(f, "Session-DAG: Knoten {n} nicht vorhanden"),
            Self::FieldTooLarge(w) => write!(f, "Session-DAG: Feld '{w}' zu groß"),
            Self::PathTooDeep => write!(f, "Session-DAG: Pfad zu tief oder zyklisch"),
        }
    }
}

impl std::error::Error for SessionDagError {}

/// Zustand eines Agentenschritts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentStateNode {
    /// Schrittkennung.
    pub step_id: String,
    /// Eingabe.
    pub prompt: String,
    /// Antwort.
    pub response: String,
    /// Bezugs-Commit des Speicherstands.
    pub snapshot_tx_id: Option<TxId>,
    /// Werkzeugausgaben.
    pub tool_outputs: Vec<String>,
    /// Knoten wurde verdichtet.
    pub compacted: bool,
}

/// Gerichtete, benannte Kante.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DagEdge {
    /// Elternknoten.
    pub parent: NodeIdx,
    /// Kindknoten.
    pub child: NodeIdx,
    /// Bezeichnung (z. B. Zweigname).
    pub label: String,
}

/// Verzweigungsbaum einer Sitzung.
#[derive(Debug, Clone)]
pub struct SessionBranchTree {
    nodes: BTreeMap<NodeIdx, AgentStateNode>,
    edges: Vec<DagEdge>,
    active_head: NodeIdx,
    next_id: NodeIdx,
}

impl Default for SessionBranchTree {
    fn default() -> Self {
        Self::new()
    }
}

fn check_len(s: &str, what: &'static str) -> Result<(), SessionDagError> {
    if s.len() > MAX_DAG_STRING_BYTES {
        Err(SessionDagError::FieldTooLarge(what))
    } else {
        Ok(())
    }
}

impl SessionBranchTree {
    /// Neuer Baum mit leerem Wurzelknoten (Index 0).
    #[must_use]
    pub fn new() -> Self {
        let mut nodes = BTreeMap::new();
        nodes.insert(
            0,
            AgentStateNode {
                step_id: String::from("root"),
                prompt: String::new(),
                response: String::new(),
                snapshot_tx_id: None,
                tool_outputs: Vec::new(),
                compacted: false,
            },
        );
        Self {
            nodes,
            edges: Vec::new(),
            active_head: 0,
            next_id: 1,
        }
    }

    fn insert_child(
        &mut self,
        parent: NodeIdx,
        node: AgentStateNode,
        label: &str,
    ) -> Result<NodeIdx, SessionDagError> {
        if !self.nodes.contains_key(&parent) {
            return Err(SessionDagError::NodeNotFound(parent));
        }
        check_len(&node.step_id, "step_id")?;
        check_len(&node.prompt, "prompt")?;
        check_len(&node.response, "response")?;
        for t in &node.tool_outputs {
            check_len(t, "tool_output")?;
        }
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        self.nodes.insert(id, node);
        self.edges.push(DagEdge {
            parent,
            child: id,
            label: label.to_owned(),
        });
        Ok(id)
    }

    /// Hängt einen Schritt an den aktiven Kopf und macht ihn zum neuen Kopf.
    ///
    /// # Errors
    /// Feld zu groß.
    pub fn append_step(&mut self, node: AgentStateNode) -> Result<NodeIdx, SessionDagError> {
        let id = self.insert_child(self.active_head, node, "next")?;
        self.active_head = id;
        Ok(id)
    }

    /// Verzweigt von `parent`; der neue Knoten wird aktiver Kopf.
    ///
    /// # Errors
    /// Elternknoten fehlt oder Feld zu groß.
    pub fn branch_from(
        &mut self,
        parent: NodeIdx,
        node: AgentStateNode,
        label: &str,
    ) -> Result<NodeIdx, SessionDagError> {
        let id = self.insert_child(parent, node, label)?;
        self.active_head = id;
        Ok(id)
    }

    /// Setzt den aktiven Kopf.
    ///
    /// # Errors
    /// Knoten fehlt.
    pub fn set_active_head(&mut self, idx: NodeIdx) -> Result<(), SessionDagError> {
        if self.nodes.contains_key(&idx) {
            self.active_head = idx;
            Ok(())
        } else {
            Err(SessionDagError::NodeNotFound(idx))
        }
    }

    /// Aktiver Kopf.
    #[must_use]
    pub fn active_head(&self) -> NodeIdx {
        self.active_head
    }

    /// Anzahl der Knoten.
    #[must_use]
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Knoten nach Index.
    #[must_use]
    pub fn get_node(&self, idx: NodeIdx) -> Option<&AgentStateNode> {
        self.nodes.get(&idx)
    }

    /// Kinder eines Knotens in Einfügereihenfolge.
    #[must_use]
    pub fn children_of(&self, idx: NodeIdx) -> Vec<NodeIdx> {
        self.edges
            .iter()
            .filter(|e| e.parent == idx)
            .map(|e| e.child)
            .collect()
    }

    /// Pfad von der Wurzel bis zum aktiven Kopf.
    ///
    /// # Errors
    /// Pfad tiefer als [`MAX_DAG_TRAVERSAL_DEPTH`] oder zyklisch.
    pub fn path_to_head(&self) -> Result<Vec<NodeIdx>, SessionDagError> {
        let parents: BTreeMap<NodeIdx, NodeIdx> =
            self.edges.iter().map(|e| (e.child, e.parent)).collect();
        let mut seen = BTreeSet::new();
        let mut path = vec![self.active_head];
        let mut cur = self.active_head;
        while let Some(&p) = parents.get(&cur) {
            if !seen.insert(cur) || path.len() > MAX_DAG_TRAVERSAL_DEPTH {
                return Err(SessionDagError::PathTooDeep);
            }
            path.push(p);
            cur = p;
        }
        path.reverse();
        Ok(path)
    }
}

fn node_key(ns: &str, idx: NodeIdx) -> Vec<u8> {
    let mut k = SESSION_DAG_PREFIX.to_vec();
    k.extend_from_slice(ns.as_bytes());
    k.extend_from_slice(b":n:");
    k.extend_from_slice(&idx.to_be_bytes());
    k
}

fn put_str(out: &mut Vec<u8>, s: &str) {
    let n = u32::try_from(s.len()).unwrap_or(u32::MAX);
    out.extend_from_slice(&n.to_le_bytes());
    out.extend_from_slice(s.as_bytes());
}

/// Schreiboperation für einen Knoten (der Aufrufer committet sie).
#[must_use]
pub fn encode_node_put(ns: &str, idx: NodeIdx, node: &AgentStateNode) -> GraphKvOp {
    let mut v = b"CSD1".to_vec();
    put_str(&mut v, &node.step_id);
    put_str(&mut v, &node.prompt);
    put_str(&mut v, &node.response);
    match node.snapshot_tx_id {
        Some(t) => {
            v.push(1);
            v.extend_from_slice(&t.0.to_le_bytes());
        }
        None => v.push(0),
    }
    v.push(u8::from(node.compacted));
    let n = u32::try_from(node.tool_outputs.len()).unwrap_or(u32::MAX);
    v.extend_from_slice(&n.to_le_bytes());
    for t in &node.tool_outputs {
        put_str(&mut v, t);
    }
    GraphKvOp::Put {
        key: node_key(ns, idx),
        value: v,
    }
}

/// Schreiboperation zum Entfernen eines Knotens.
#[must_use]
pub fn encode_node_delete(ns: &str, idx: NodeIdx) -> GraphKvOp {
    GraphKvOp::Delete {
        key: node_key(ns, idx),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(s: &str) -> AgentStateNode {
        AgentStateNode {
            step_id: s.into(),
            prompt: "p".into(),
            response: "r".into(),
            snapshot_tx_id: Some(TxId(7)),
            tool_outputs: vec!["t".into()],
            compacted: false,
        }
    }

    #[test]
    fn append_und_pfad() {
        let mut t = SessionBranchTree::new();
        let a = t.append_step(n("a")).unwrap();
        let b = t.append_step(n("b")).unwrap();
        assert_eq!(t.path_to_head().unwrap(), vec![0, a, b]);
        assert_eq!(t.node_count(), 3);
    }

    #[test]
    fn verzweigung_und_kopfwechsel() {
        let mut t = SessionBranchTree::new();
        let a = t.append_step(n("a")).unwrap();
        let c = t.branch_from(0, n("c"), "alt").unwrap();
        assert_eq!(t.children_of(0), vec![a, c]);
        t.set_active_head(a).unwrap();
        assert_eq!(t.path_to_head().unwrap(), vec![0, a]);
    }

    #[test]
    fn fehlende_knoten_und_grenzen() {
        let mut t = SessionBranchTree::new();
        assert_eq!(t.set_active_head(9), Err(SessionDagError::NodeNotFound(9)));
        assert!(t.branch_from(9, n("x"), "l").is_err());
        let mut big = n("x");
        big.prompt = "a".repeat(MAX_DAG_STRING_BYTES + 1);
        assert_eq!(
            t.append_step(big),
            Err(SessionDagError::FieldTooLarge("prompt"))
        );
        assert_eq!(t.node_count(), 1);
    }

    #[test]
    fn encoding_deterministisch_unter_praefix() {
        let a = encode_node_put("s", 3, &n("a"));
        let b = encode_node_put("s", 3, &n("a"));
        assert_eq!(a, b);
        match a {
            GraphKvOp::Put { key, .. } => assert!(key.starts_with(SESSION_DAG_PREFIX)),
            GraphKvOp::Delete { .. } => panic!("Put erwartet"),
        }
        assert!(matches!(
            encode_node_delete("s", 3),
            GraphKvOp::Delete { .. }
        ));
    }
}
