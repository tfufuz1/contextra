//! Einziger Weg ins Netz (`INV-EGRESS-1`, `B-650`).
//!
//! Nur dieses Modul besitzt einen `reqwest::Client`. Endpunkte erreichen ihn allein über
//! [`Transport::get`] und [`Transport::post`]; beide verlangen einen `ApprovedEndpoint`, den nur
//! `EndpointPolicy::approve` ausstellt. Antworten gibt es nur als [`BoundedResponse`] mit
//! Größengrenze. Ein neuer Endpunkt kann so weder Prüfung noch Grenze auslassen.
//! `tests/egress_single_path.rs` wacht darüber, dass kein zweiter Client entsteht.

use super::circuit_breaker::CircuitBreaker;
use super::config::OllamaConfig;
use super::dns_guard::{find_egress_denied, GuardedResolver, SystemResolver};
use super::errors::classify_reqwest_error;
use super::policy::{ApprovedEndpoint, EgressAuditSink, EndpointPolicy, PayloadGate};
use crate::error::{OllamaError, Result};
use contextra_ports::Clock;
use reqwest::dns::Resolve;
use reqwest::StatusCode;
use std::sync::Arc;
use std::time::Duration;

/// Geprüfter Zugang zum Inferenzserver.
#[derive(Clone)]
pub(crate) struct Transport {
    /// `Err` hält den Baufehler fest; es gibt bewusst keinen Ersatz-Client ohne Härtung.
    http: std::result::Result<reqwest::Client, String>,
    policy: EndpointPolicy,
    /// Basis-URL eines Unix-Sockets; der HTTP-Client verbindet dann nur dorthin.
    unix_base: Option<String>,
    max_response_bytes: usize,
    pub(super) audit_sink: Arc<dyn EgressAuditSink>,
    pub(super) payload_gate: Arc<dyn PayloadGate>,
    pub(super) clock: Arc<dyn Clock>,
    breaker: Arc<CircuitBreaker>,
}

impl std::fmt::Debug for Transport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Transport")
            .field("build_error", &self.http.as_ref().err())
            .field("policy", &self.policy)
            .field("max_response_bytes", &self.max_response_bytes)
            .field("breaker", &self.breaker)
            .finish_non_exhaustive()
    }
}

impl Transport {
    pub(super) fn new(
        config: &OllamaConfig,
        audit_sink: Arc<dyn EgressAuditSink>,
        payload_gate: Arc<dyn PayloadGate>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            http: build_client(config, Arc::new(SystemResolver)),
            policy: config.policy.clone(),
            unix_base: unix_socket(&config.base_url).map(|(base, _path)| base),
            max_response_bytes: config.max_response_bytes,
            audit_sink,
            payload_gate,
            clock,
            breaker: Arc::new(CircuitBreaker::new(
                config.failure_threshold,
                config.circuit_reset_timeout,
            )),
        }
    }

    /// Fehler beim Bau des HTTP-Clients, falls einer auftrat.
    pub(super) fn build_error(&self) -> Option<&str> {
        self.http.as_ref().err().map(String::as_str)
    }

    /// Meldet eine vollständig verarbeitete Antwort an den Circuit-Breaker.
    pub(crate) fn record_success(&self) {
        self.breaker.record_success();
    }

    /// Prüft Nutztexte vorab, etwa bevor eine große Menge in Teilen gesendet wird.
    pub(super) fn check_payload(&self, texts: &[&str]) -> Result<()> {
        texts
            .iter()
            .try_for_each(|text| self.payload_gate.check_payload(text))
    }

    /// `GET` ohne Nutztexte. `timeout` ersetzt das Zeitlimit der Konfiguration.
    pub(crate) async fn get(
        &self,
        url: &str,
        context: &str,
        timeout: Option<Duration>,
    ) -> Result<BoundedResponse> {
        let (http, endpoint) = self.admit(url, &[])?;
        let (url, label) = endpoint.into_parts();
        let mut request = http.get(url);
        if let Some(timeout) = timeout {
            request = request.timeout(timeout);
        }
        self.dispatch(request, &label, context).await
    }

    /// `POST` mit JSON-Körper. `texts` sind alle Nutztexte im Körper; sie laufen durch das
    /// [`PayloadGate`]. Leer nur, wenn der Körper keine Nutztexte enthält.
    pub(crate) async fn post<B: serde::Serialize + ?Sized>(
        &self,
        url: &str,
        context: &str,
        body: &B,
        texts: &[&str],
    ) -> Result<BoundedResponse> {
        let (http, endpoint) = self.admit(url, texts)?;
        let (url, label) = endpoint.into_parts();
        self.dispatch(http.post(url).json(body), &label, context)
            .await
    }

    /// Alle Prüfungen vor dem Senden.
    fn admit(&self, url: &str, texts: &[&str]) -> Result<(&reqwest::Client, ApprovedEndpoint)> {
        let http = self
            .http
            .as_ref()
            .map_err(|e| OllamaError::Internal(format!("Client construction failed: {e}")))?;
        let endpoint = if url.starts_with("unix:") {
            self.approve_unix(url)?
        } else {
            self.policy.approve(url, self.audit_sink.as_ref())?
        };
        self.breaker
            .check(self.clock.as_ref())
            .map_err(|_msg| OllamaError::CircuitBreakerOpen)?;
        self.check_payload(texts)?;
        Ok((http, endpoint))
    }

    /// Die Basis-URL ist genau der Socket-Pfad: Er wird gegen die Freigabeliste geprüft, der
    /// Rest dahinter ist der API-Pfad.
    fn approve_unix(&self, url: &str) -> Result<ApprovedEndpoint> {
        let parts = self.unix_base.as_deref().and_then(|base| {
            let api_path = url.strip_prefix(base)?;
            api_path.starts_with('/').then_some((base, api_path))
        });
        let Some((base, api_path)) = parts else {
            return Err(OllamaError::InvalidInput(
                "Unix socket endpoints need a valid unix base URL on a Unix platform".into(),
            ));
        };
        self.policy
            .approve(base, self.audit_sink.as_ref())?
            .over_socket(api_path)
    }

    async fn dispatch(
        &self,
        request: reqwest::RequestBuilder,
        label: &str,
        context: &str,
    ) -> Result<BoundedResponse> {
        match request.send().await {
            // Weiterleitungen folgt der Client nicht; ihr Ziel ist nicht freigegeben.
            Ok(response) if response.status().is_redirection() => {
                let status = response.status().as_u16();
                Err(self.deny(label, &format!("redirect refused (HTTP {status})")))
            }
            Ok(inner) => {
                if inner.status().is_server_error() {
                    self.breaker.record_failure(self.clock.as_ref());
                }
                Ok(BoundedResponse {
                    inner,
                    max_bytes: self.max_response_bytes,
                    received: 0,
                    breaker: self.breaker.clone(),
                    clock: self.clock.clone(),
                })
            }
            Err(e) => {
                // Eine Ablehnung sagt nichts über den Zustand des Servers: kein Breaker-Fehler.
                if let Some(denied) = find_egress_denied(&e) {
                    return Err(self.deny(label, &denied.to_string()));
                }
                self.breaker.record_failure(self.clock.as_ref());
                Err(classify_reqwest_error(e, label, context))
            }
        }
    }

    fn deny(&self, label: &str, reason: &str) -> OllamaError {
        self.audit_sink.audit_egress(label, false, reason);
        OllamaError::EgressViolation(format!("{reason} ({label})"))
    }
}

/// Baut den einzigen HTTP-Client: kein Proxy aus der Umgebung, keine Weiterleitungen,
/// Adressprüfung im Resolver.
fn build_client(
    config: &OllamaConfig,
    lookup: Arc<dyn Resolve>,
) -> std::result::Result<reqwest::Client, String> {
    let builder = reqwest::Client::builder()
        .timeout(config.request_timeout)
        .connect_timeout(config.connect_timeout)
        .read_timeout(config.read_timeout)
        .redirect(reqwest::redirect::Policy::none())
        .no_proxy()
        .dns_resolver(Arc::new(GuardedResolver::new(
            config.policy.clone(),
            lookup,
        )))
        .pool_max_idle_per_host(8);
    #[cfg(unix)]
    let builder = match unix_socket(&config.base_url) {
        Some((_base, path)) => builder.unix_socket(path),
        None => builder,
    };
    builder.build().map_err(|e| e.to_string())
}

/// Basis-URL ohne Schrägstrich am Ende und Socket-Pfad, wenn die URL einen Unix-Socket nennt.
/// Der Pfad ist derselbe, den [`EndpointPolicy`] prüft.
fn unix_socket(base_url: &str) -> Option<(String, std::path::PathBuf)> {
    if !cfg!(unix) || !base_url.starts_with("unix:") {
        return None;
    }
    let base = base_url.trim_end_matches('/');
    match reqwest::Url::parse(base) {
        Ok(url) => Some((base.to_string(), url.path().into())),
        // Unlesbar: `approve_unix` lehnt jede Anfrage ab.
        Err(_unparsable) => None,
    }
}

/// Antwort, deren Körper nur bis `max_response_bytes` gelesen werden kann.
pub(crate) struct BoundedResponse {
    inner: reqwest::Response,
    max_bytes: usize,
    received: usize,
    breaker: Arc<CircuitBreaker>,
    clock: Arc<dyn Clock>,
}

impl BoundedResponse {
    pub(crate) fn status(&self) -> StatusCode {
        self.inner.status()
    }

    /// Nächstes Stück des Körpers; `None` am Ende.
    pub(crate) async fn next_chunk(&mut self) -> Result<Option<Vec<u8>>> {
        if self.received == 0 {
            if let Some(len) = self.inner.content_length() {
                if usize::try_from(len).unwrap_or(usize::MAX) > self.max_bytes {
                    return Err(OllamaError::InvalidInput(format!(
                        "Response size limit exceeded: content length {len} bytes exceeds maximum allowed limit of {} bytes",
                        self.max_bytes
                    )));
                }
            }
        }
        let chunk = self.inner.chunk().await.map_err(|e| {
            // Ein 5xx hat schon beim Empfang der Kopfzeilen gezählt.
            if !self.inner.status().is_server_error() {
                self.breaker.record_failure(self.clock.as_ref());
            }
            let timeout = e.is_timeout();
            let e = e.without_url();
            if timeout {
                OllamaError::Timeout(format!("Network stream read timed out: {e}"))
            } else {
                OllamaError::Server(format!("Network stream read error: {e}"))
            }
        })?;
        let Some(chunk) = chunk else {
            return Ok(None);
        };
        self.received = self.received.saturating_add(chunk.len());
        if self.received > self.max_bytes {
            return Err(OllamaError::InvalidInput(format!(
                "Response size limit exceeded: cumulative stream body exceeded maximum allowed limit of {} bytes",
                self.max_bytes
            )));
        }
        Ok(Some(chunk.to_vec()))
    }

    /// Ganzer Körper.
    pub(crate) async fn bytes(mut self) -> Result<Vec<u8>> {
        let mut body = Vec::new();
        while let Some(chunk) = self.next_chunk().await? {
            body.extend_from_slice(&chunk);
        }
        Ok(body)
    }

    /// `true`, wenn der Server das Modell nicht kennt (404 oder entsprechender Text).
    /// Der Text selbst wird nie weitergegeben, er kann Eingaben wiederholen.
    pub(crate) async fn reports_missing_model(self) -> bool {
        let status = self.status();
        if status == StatusCode::NOT_FOUND {
            return true;
        }
        match self.bytes().await {
            Ok(body) => {
                let body = String::from_utf8_lossy(&body).to_lowercase();
                body.contains("model") && body.contains("not found")
            }
            Err(e) => {
                tracing::warn!(%status, error = %e, "Fehlerantwort nicht lesbar");
                false
            }
        }
    }
}

#[cfg(test)]
impl Transport {
    /// Zustand nach gescheitertem Bau des HTTP-Clients.
    pub(super) fn fail_build(&mut self, reason: &str) {
        self.http = Err(reason.to_string());
    }

    /// Ersetzt nur die Namensauflösung; die Prüfung davor und danach bleibt die echte.
    pub(super) fn set_lookup(&mut self, config: &OllamaConfig, lookup: Arc<dyn Resolve>) {
        self.http = build_client(config, lookup);
    }
}
