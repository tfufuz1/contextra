use crate::error::{OllamaError, Result};
use reqwest::Url;
use serde::{Deserialize, Serialize};
use std::net::IpAddr;
use std::path::PathBuf;

/// Trait for auditing remote egress access attempts.
pub trait EgressAuditSink: Send + Sync + std::fmt::Debug {
    /// Called when an egress check is performed for a remote (non-loopback) endpoint, and for
    /// every denial. `endpoint` is reduced to scheme, host and port: credentials, path and query
    /// never reach the audit.
    fn audit_egress(&self, endpoint: &str, allowed: bool, reason: &str);

    /// Returns `true` if this audit sink is a no-op sink (default).
    fn is_noop(&self) -> bool {
        false
    }
}

/// Trait zur Vorab-Prüfung von Nutzlasten vor dem Versand (z.B. Privacy/Egress-Filter).
pub trait PayloadGate: Send + Sync + std::fmt::Debug {
    /// Prüft den Payload-Inhalt vor dem Senden. Gibt `Ok(())` zurück oder bricht fail-closed ab.
    fn check_payload(&self, payload: &str) -> Result<()>;
}

/// Standard-Implementierung von `PayloadGate`, die alle Nutzlasten passieren lässt.
#[derive(Debug, Default, Clone, Copy)]
pub struct PermissivePayloadGate;

impl PayloadGate for PermissivePayloadGate {
    fn check_payload(&self, _payload: &str) -> Result<()> {
        Ok(())
    }
}

/// Default no-op implementation of `EgressAuditSink`.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoopEgressAuditSink;

impl EgressAuditSink for NoopEgressAuditSink {
    fn audit_egress(&self, _endpoint: &str, _allowed: bool, _reason: &str) {}

    fn is_noop(&self) -> bool {
        true
    }
}

/// Endpoint policy governing allowed egress destinations for Ollama requests.
#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EndpointPolicy {
    /// Whether non-loopback remote endpoints are permitted. Default: `false`.
    pub allow_remote: bool,
    /// Explicit allowlist of allowed remote hosts or host:port strings (e.g. `"ollama.internal:11434"`, `"192.168.1.50"`).
    pub allowed_remote_hosts: Vec<String>,
    /// Explicit list of allowed Unix domain socket paths.
    pub allowed_unix_sockets: Vec<PathBuf>,
}

impl EndpointPolicy {
    /// Creates a default loopback-only policy.
    pub fn loopback_only() -> Self {
        Self::default()
    }

    /// Checks whether the given endpoint URL is permitted under this policy.
    ///
    /// Loopback endpoints (`127.0.0.0/8`, `::1`, `localhost`) and permitted Unix sockets
    /// are allowed by default.
    /// Non-loopback destinations require `allow_remote = true` AND matching an entry in `allowed_remote_hosts`.
    /// Every remote usage triggers a call to `audit_sink.audit_egress`.
    ///
    /// Geprüft wird hier die URL. Die Adressen, auf die ein Name auflöst, prüft der Resolver
    /// beim Verbinden nach derselben Regel:
    /// - `localhost` darf nur auf Loopback zeigen, auch wenn `allow_remote` gesetzt ist.
    /// - Ein freigegebener entfernter Host darf private und öffentliche Adressen haben, aber nie
    ///   Loopback, link-lokale (`169.254.0.0/16` mit Cloud-Metadaten, `fe80::/10`),
    ///   unspezifizierte, Multicast- oder Broadcast-Adressen. Das gilt auch für IP-Literale in
    ///   der Freigabeliste.
    ///   Ein solcher Name, der auf Loopback zeigt (etwa der eigene Rechnername), wird damit
    ///   abgelehnt; für lokale Server gilt `localhost` oder die IP.
    /// - Jeder andere Name wird gar nicht erst aufgelöst.
    pub fn check_endpoint(&self, endpoint: &str, audit_sink: &dyn EgressAuditSink) -> Result<()> {
        self.approve(endpoint, audit_sink).map(|_approved| ())
    }

    /// Wie [`Self::check_endpoint`], liefert aber die geprüfte URL. Nur sie wird gesendet.
    pub(super) fn approve(
        &self,
        endpoint: &str,
        audit_sink: &dyn EgressAuditSink,
    ) -> Result<ApprovedEndpoint> {
        let deny = |label: &str, reason: &str| {
            audit_sink.audit_egress(label, false, reason);
            Err(OllamaError::EgressViolation(format!("{reason} ({label})")))
        };
        let url = match Url::parse(endpoint) {
            Ok(url) => url,
            Err(e) => return deny(UNREADABLE_ENDPOINT, &format!("Invalid endpoint URL: {e}")),
        };
        let label = endpoint_label(&url);
        match self.decide(&url, audit_sink.is_noop()) {
            Ok(Destination::Local) => {}
            Ok(Destination::Remote) => {
                audit_sink.audit_egress(&label, true, "Approved by allowlist");
            }
            Err(reason) => return deny(&label, reason),
        }
        Ok(ApprovedEndpoint { url, label })
    }

    fn decide(
        &self,
        url: &Url,
        noop_audit: bool,
    ) -> std::result::Result<Destination, &'static str> {
        if !url.username().is_empty() || url.password().is_some() {
            return Err("Userinfo in endpoint URL is forbidden");
        }
        if url.scheme() == "unix" {
            // `unix://run/x.sock` hieße Host `run`, Pfad `/x.sock`: nicht das Gemeinte.
            if url.host_str().is_some_and(|host| !host.is_empty())
                || url.query().is_some()
                || url.fragment().is_some()
            {
                return Err("Unix socket URL must be unix:///path without query or fragment");
            }
            return if self
                .allowed_unix_sockets
                .contains(&PathBuf::from(url.path()))
            {
                Ok(Destination::Local)
            } else {
                Err("Unix socket path is not in allowed_unix_sockets")
            };
        }
        if url.scheme() != "http" && url.scheme() != "https" {
            return Err("Unsupported scheme in endpoint URL");
        }
        let Some(host) = url.host_str().map(str::to_lowercase) else {
            return Err("Missing host in endpoint URL");
        };
        // `Url` schreibt IPv4 bereits in Normalform (`2130706433`, `0x7f.1` → `127.0.0.1`).
        let bare_host = host
            .strip_prefix('[')
            .and_then(|h| h.strip_suffix(']'))
            .unwrap_or(&host);
        // `Err` heißt hier nur: ein Name, kein IP-Literal.
        let literal = bare_host.parse::<IpAddr>();

        if host == LOCALHOST || matches!(literal, Ok(ip) if AddressRule::Loopback.check(ip).is_ok())
        {
            return Ok(Destination::Local);
        }
        if noop_audit {
            return Err(
                "AuditSinkRequired: Remote egress requires an explicit non-noop audit sink",
            );
        }
        if !self.allow_remote {
            return Err("Remote egress rejected: allow_remote is false");
        }
        let port = url.port_or_known_default().unwrap_or(80);
        let host_port = format!("{host}:{port}");
        let listed = self.allowed_remote_hosts.iter().any(|entry| {
            let entry = entry.to_lowercase();
            entry == host || entry == host_port || entry == bare_host
        });
        if !listed {
            return Err("Remote host is not in allowed_remote_hosts allowlist");
        }
        if let Ok(ip) = literal {
            AddressRule::Remote.check(ip)?;
        }
        Ok(Destination::Remote)
    }

    /// Adressregel für einen aufzulösenden Namen; `None`, wenn er nicht freigegeben ist.
    pub(super) fn rule_for_name(&self, name: &str) -> Option<AddressRule> {
        if name == LOCALHOST {
            return Some(AddressRule::Loopback);
        }
        let listed = self.allow_remote
            && self.allowed_remote_hosts.iter().any(|entry| {
                let entry = entry.to_lowercase();
                // Den Port prüft `decide`; der Resolver kennt ihn nicht.
                entry.split(':').next() == Some(name)
            });
        listed.then_some(AddressRule::Remote)
    }
}

const LOCALHOST: &str = "localhost";
const METADATA_V6: std::net::Ipv6Addr =
    std::net::Ipv6Addr::new(0xfd00, 0x0ec2, 0, 0, 0, 0, 0, 0x254);
const UNREADABLE_ENDPOINT: &str = "<unreadable URL>";

enum Destination {
    Local,
    Remote,
}

/// Welche Adressen ein freigegebener Host haben darf.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AddressRule {
    /// Nur Loopback.
    Loopback,
    /// Private und öffentliche Unicast-Adressen, kein Loopback.
    Remote,
}

impl AddressRule {
    /// IPv4 in IPv6 (`::ffff:a.b.c.d`) zählt als IPv4. Für entfernte Hosts gilt das auch im
    /// bekannten NAT64-Präfix `64:ff9b::/96`; für `localhost` nicht, denn über ein Gateway ist
    /// nichts lokal.
    pub(super) fn check(self, ip: IpAddr) -> std::result::Result<(), &'static str> {
        let ip = match (self, ip.to_canonical()) {
            (Self::Remote, ip) => embedded_nat64(ip),
            (Self::Loopback, ip) => ip,
        };
        let link_local = match ip {
            IpAddr::V4(v4) => v4.is_link_local(),
            IpAddr::V6(v6) => v6.is_unicast_link_local(),
        };
        let this_network = matches!(ip, IpAddr::V4(v4) if v4.octets().first() == Some(&0));
        // Cloud-Metadaten über IPv6 liegen im privaten Bereich, nicht im link-lokalen.
        let metadata = ip == IpAddr::V6(METADATA_V6);
        match self {
            Self::Loopback if ip.is_loopback() => Ok(()),
            Self::Loopback => Err("address is not loopback"),
            Self::Remote if ip.is_loopback() => Err("loopback address for a remote host"),
            Self::Remote if link_local => Err("link-local address is forbidden"),
            Self::Remote if metadata => Err("cloud metadata address is forbidden"),
            Self::Remote if ip.is_unspecified() || this_network => {
                Err("unspecified address is forbidden")
            }
            Self::Remote
                if ip.is_multicast() || ip == IpAddr::V4(std::net::Ipv4Addr::BROADCAST) =>
            {
                Err("multicast or broadcast address is forbidden")
            }
            Self::Remote => Ok(()),
        }
    }
}

/// IPv4-Ziel einer Adresse aus `64:ff9b::/96`, sonst die Adresse selbst.
fn embedded_nat64(ip: IpAddr) -> IpAddr {
    let IpAddr::V6(v6) = ip else { return ip };
    match v6.segments() {
        [0x64, 0xff9b, 0, 0, 0, 0, high, low] => {
            let [a, b] = high.to_be_bytes();
            let [c, d] = low.to_be_bytes();
            IpAddr::V4(std::net::Ipv4Addr::new(a, b, c, d))
        }
        _ => ip,
    }
}

/// Von [`EndpointPolicy::approve`] freigegebenes Ziel. Die Felder sind privat, damit es
/// anders nicht entstehen kann.
pub(super) struct ApprovedEndpoint {
    url: Url,
    label: String,
}

impl ApprovedEndpoint {
    /// Ersetzt die freigegebene Socket-URL durch die Anfrage-URL. Der Host ist ein Platzhalter:
    /// Der Client ist fest an den Socket gebunden und löst nichts auf.
    pub(super) fn over_socket(self, api_path: &str) -> Result<Self> {
        let url = Url::parse(&format!("http://localhost{api_path}"))
            .map_err(|e| OllamaError::Internal(format!("Invalid API path: {e}")))?;
        Ok(Self {
            url,
            label: self.label,
        })
    }

    /// Geprüfte URL und ihre Kurzform für Meldungen.
    pub(super) fn into_parts(self) -> (Url, String) {
        (self.url, self.label)
    }
}

/// Kurzform für Fehler, Log und Audit: Schema, Host und Port. Zugangsdaten, Pfad und
/// Abfrage fehlen, sie können Geheimnisse enthalten.
fn endpoint_label(url: &Url) -> String {
    match url.scheme() {
        "http" | "https" => url.origin().ascii_serialization(),
        "unix" => format!("unix://{}", url.path()),
        _ => UNREADABLE_ENDPOINT.to_string(),
    }
}

/// [`endpoint_label`] für eine noch ungeprüfte Zeichenkette.
pub(crate) fn redact_endpoint(endpoint: &str) -> String {
    match Url::parse(endpoint) {
        Ok(url) => endpoint_label(&url),
        Err(_unparsable) => UNREADABLE_ENDPOINT.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    #[derive(Debug, Default)]
    struct MockAuditSink {
        calls: Arc<AtomicUsize>,
        last_allowed: Arc<parking_lot::Mutex<Option<bool>>>,
    }

    impl EgressAuditSink for MockAuditSink {
        fn audit_egress(&self, _endpoint: &str, allowed: bool, _reason: &str) {
            self.calls.fetch_add(1, Ordering::SeqCst);
            *self.last_allowed.lock() = Some(allowed);
        }
    }

    struct TestCase {
        endpoint: &'static str,
        allow_remote: bool,
        allowed_remote_hosts: Vec<&'static str>,
        allowed_unix_sockets: Vec<&'static str>,
        expect_ok: bool,
        expect_audit_call: bool,
    }

    #[test]
    fn test_endpoint_policy_table_driven() {
        let cases = vec![
            // Loopback cases (Default policy: allow_remote = false)
            TestCase {
                endpoint: "http://127.0.0.1:11434",
                allow_remote: false,
                allowed_remote_hosts: vec![],
                allowed_unix_sockets: vec![],
                expect_ok: true,
                expect_audit_call: false,
            },
            TestCase {
                endpoint: "http://127.0.0.2:11434",
                allow_remote: false,
                allowed_remote_hosts: vec![],
                allowed_unix_sockets: vec![],
                expect_ok: true,
                expect_audit_call: false,
            },
            TestCase {
                endpoint: "http://[::1]:11434",
                allow_remote: false,
                allowed_remote_hosts: vec![],
                allowed_unix_sockets: vec![],
                expect_ok: true,
                expect_audit_call: false,
            },
            TestCase {
                endpoint: "http://localhost:11434",
                allow_remote: false,
                allowed_remote_hosts: vec![],
                allowed_unix_sockets: vec![],
                expect_ok: true,
                expect_audit_call: false,
            },
            TestCase {
                endpoint: "http://[::ffff:127.0.0.1]:11434",
                allow_remote: false,
                allowed_remote_hosts: vec![],
                allowed_unix_sockets: vec![],
                expect_ok: true,
                expect_audit_call: false,
            },
            // Evasion / Suffix tricks (MUST fail & call audit)
            TestCase {
                endpoint: "http://127.0.0.1.evil.com:11434",
                allow_remote: false,
                allowed_remote_hosts: vec![],
                allowed_unix_sockets: vec![],
                expect_ok: false,
                expect_audit_call: true,
            },
            TestCase {
                endpoint: "http://localhost.evil.com:11434",
                allow_remote: false,
                allowed_remote_hosts: vec![],
                allowed_unix_sockets: vec![],
                expect_ok: false,
                expect_audit_call: true,
            },
            TestCase {
                endpoint: "http://evil.localhost:11434",
                allow_remote: false,
                allowed_remote_hosts: vec![],
                allowed_unix_sockets: vec![],
                expect_ok: false,
                expect_audit_call: true,
            },
            // Userinfo tricks (MUST fail & call audit)
            TestCase {
                endpoint: "http://admin:secret@127.0.0.1:11434",
                allow_remote: false,
                allowed_remote_hosts: vec![],
                allowed_unix_sockets: vec![],
                expect_ok: false,
                expect_audit_call: true,
            },
            TestCase {
                endpoint: "http://user@localhost:11434",
                allow_remote: false,
                allowed_remote_hosts: vec![],
                allowed_unix_sockets: vec![],
                expect_ok: false,
                expect_audit_call: true,
            },
            // IPv6 mapped non-loopback address
            TestCase {
                endpoint: "http://[::ffff:192.168.1.1]:11434",
                allow_remote: false,
                allowed_remote_hosts: vec![],
                allowed_unix_sockets: vec![],
                expect_ok: false,
                expect_audit_call: true,
            },
            // Remote hosts without allow_remote
            TestCase {
                endpoint: "http://192.168.1.100:11434",
                allow_remote: false,
                allowed_remote_hosts: vec!["192.168.1.100"],
                allowed_unix_sockets: vec![],
                expect_ok: false,
                expect_audit_call: true,
            },
            TestCase {
                endpoint: "http://ollama.internal:11434",
                allow_remote: false,
                allowed_remote_hosts: vec!["ollama.internal"],
                allowed_unix_sockets: vec![],
                expect_ok: false,
                expect_audit_call: true,
            },
            // Remote hosts WITH allow_remote and matching allowlist
            TestCase {
                endpoint: "http://ollama.internal:11434",
                allow_remote: true,
                allowed_remote_hosts: vec!["ollama.internal"],
                allowed_unix_sockets: vec![],
                expect_ok: true,
                expect_audit_call: true,
            },
            TestCase {
                endpoint: "http://192.168.1.50:11434",
                allow_remote: true,
                allowed_remote_hosts: vec!["192.168.1.50:11434"],
                allowed_unix_sockets: vec![],
                expect_ok: true,
                expect_audit_call: true,
            },
            // Remote host WITH allow_remote but NOT in allowlist
            TestCase {
                endpoint: "http://untrusted.server.com:11434",
                allow_remote: true,
                allowed_remote_hosts: vec!["ollama.internal"],
                allowed_unix_sockets: vec![],
                expect_ok: false,
                expect_audit_call: true,
            },
            // Unix socket allowed
            TestCase {
                endpoint: "unix:///var/run/ollama.sock",
                allow_remote: false,
                allowed_remote_hosts: vec![],
                allowed_unix_sockets: vec!["/var/run/ollama.sock"],
                expect_ok: true,
                expect_audit_call: false,
            },
            TestCase {
                endpoint: "unix://var/run/ollama.sock",
                allow_remote: false,
                allowed_remote_hosts: vec![],
                allowed_unix_sockets: vec!["/run/ollama.sock"],
                expect_ok: false,
                expect_audit_call: true,
            },
            // Unix socket NOT allowed
            TestCase {
                endpoint: "unix:///tmp/evil.sock",
                allow_remote: false,
                allowed_remote_hosts: vec![],
                allowed_unix_sockets: vec!["/var/run/ollama.sock"],
                expect_ok: false,
                expect_audit_call: true,
            },
        ];

        for (idx, tc) in cases.into_iter().enumerate() {
            let policy = EndpointPolicy {
                allow_remote: tc.allow_remote,
                allowed_remote_hosts: tc
                    .allowed_remote_hosts
                    .iter()
                    .map(|s| s.to_string())
                    .collect(),
                allowed_unix_sockets: tc.allowed_unix_sockets.iter().map(PathBuf::from).collect(),
            };
            let audit = MockAuditSink::default();
            let res = policy.check_endpoint(tc.endpoint, &audit);

            assert_eq!(
                res.is_ok(),
                tc.expect_ok,
                "Case #{idx} failed for endpoint '{}': expected_ok={}, got {:?}",
                tc.endpoint,
                tc.expect_ok,
                res
            );

            assert_eq!(
                audit.calls.load(Ordering::SeqCst) > 0,
                tc.expect_audit_call,
                "Case #{idx} failed for endpoint '{}': expected_audit_call={}, got_calls={}",
                tc.endpoint,
                tc.expect_audit_call,
                audit.calls.load(Ordering::SeqCst)
            );
        }
    }
}
