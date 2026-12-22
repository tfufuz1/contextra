//! Namensauflösung mit Adressprüfung (`INV-EGRESS-1`, `B-650`).
//!
//! `reqwest` verbindet genau mit den hier gelieferten Adressen. Prüfung und Verbindung sehen
//! damit dieselbe DNS-Antwort; ein Wechsel dazwischen (DNS-Rebinding) ist nicht möglich.
//! IP-Literale erreichen den Resolver nie, sie prüft `EndpointPolicy::approve`.

use super::policy::EndpointPolicy;
use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use std::error::Error;
use std::net::SocketAddr;
use std::sync::Arc;

/// Ablehnung durch den Resolver. Eigener Typ, damit sie in der `source()`-Kette von
/// `reqwest::Error` erkennbar bleibt und nicht als Netzwerkfehler wiederholt wird.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub(super) struct EgressDenied(String);

/// Sucht eine Ablehnung des Resolvers in der Fehlerkette.
pub(super) fn find_egress_denied(err: &reqwest::Error) -> Option<&EgressDenied> {
    let mut next = err.source();
    while let Some(err) = next {
        if let Some(denied) = err.downcast_ref::<EgressDenied>() {
            return Some(denied);
        }
        // `io::Error::source()` überspringt den eingepackten Fehler selbst.
        next = match err
            .downcast_ref::<std::io::Error>()
            .and_then(|io| io.get_ref())
        {
            Some(inner) => Some(inner),
            None => err.source(),
        };
    }
    None
}

/// Systemauflösung (`getaddrinfo`, also mit `/etc/hosts`).
#[derive(Debug)]
pub(super) struct SystemResolver;

impl Resolve for SystemResolver {
    fn resolve(&self, name: Name) -> Resolving {
        Box::pin(async move {
            let addrs: Vec<SocketAddr> =
                tokio::net::lookup_host((name.as_str(), 0)).await?.collect();
            Ok(Box::new(addrs.into_iter()) as Addrs)
        })
    }
}

/// Löst nur freigegebene Namen auf und verwirft die ganze Antwort, sobald eine Adresse
/// unzulässig ist.
pub(super) struct GuardedResolver {
    policy: EndpointPolicy,
    lookup: Arc<dyn Resolve>,
}

impl GuardedResolver {
    pub(super) fn new(policy: EndpointPolicy, lookup: Arc<dyn Resolve>) -> Self {
        Self { policy, lookup }
    }
}

impl Resolve for GuardedResolver {
    fn resolve(&self, name: Name) -> Resolving {
        let host = name.as_str().to_lowercase();
        // Vor der Abfrage: Schon der angefragte Name wäre ein Abfluss.
        let Some(rule) = self.policy.rule_for_name(&host) else {
            let denied = EgressDenied(format!("host '{host}' is not allowed by policy"));
            return Box::pin(std::future::ready(Err(denied.into())));
        };
        let pending = self.lookup.resolve(name);
        Box::pin(async move {
            // Ein Ausfall der Auflösung ist kein Regelverstoß: Er bleibt ein Netzfehler
            // (Wiederholung, Breaker). Verbunden wird auch dann nicht.
            let addrs: Vec<SocketAddr> = pending.await?.collect();
            if addrs.is_empty() {
                return Err(std::io::Error::other(format!("host '{host}' has no address")).into());
            }
            for addr in &addrs {
                if let Err(reason) = rule.check(addr.ip()) {
                    let ip = addr.ip();
                    return Err(
                        EgressDenied(format!("host '{host}' resolves to {ip}: {reason}")).into(),
                    );
                }
            }
            Ok(Box::new(addrs.into_iter()) as Addrs)
        })
    }
}
