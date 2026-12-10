//! Testhelfer: fängt `tracing`-Ereignisse des aktuellen Threads ab.
//!
//! Ein einziger globaler Subscriber schreibt in einen thread-lokalen Puffer. Thread-lokale
//! Subscriber (`set_default`) in parallelen Tests reichen nicht: `tracing` speichert die
//! Interest-Entscheidung je Callsite global, ein Test-Thread ohne Subscriber kann eine
//! Warnung dann für alle abschalten.

use std::cell::RefCell;
use std::sync::OnceLock;

use tracing_subscriber::layer::SubscriberExt;

thread_local! {
    static PUFFER: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
}

struct ThreadPuffer;

impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for ThreadPuffer {
    fn on_event(
        &self,
        event: &tracing::Event<'_>,
        _ctx: tracing_subscriber::layer::Context<'_, S>,
    ) {
        PUFFER.with(|p| {
            if let Some(logs) = p.borrow_mut().as_mut() {
                let mut text = Felder(String::new());
                event.record(&mut text);
                logs.push(text.0);
            }
        });
    }
}

struct Felder(String);

impl tracing::field::Visit for Felder {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        self.0.push_str(&format!("{}={:?} ", field.name(), value));
    }
}

/// Beginnt die Aufzeichnung für den aktuellen Thread (verwirft Älteres).
pub(crate) fn start() {
    static GLOBAL: OnceLock<()> = OnceLock::new();
    GLOBAL.get_or_init(|| {
        tracing::subscriber::set_global_default(tracing_subscriber::registry().with(ThreadPuffer))
            .expect("globaler Test-Subscriber");
    });
    PUFFER.with(|p| *p.borrow_mut() = Some(Vec::new()));
}

/// Beendet die Aufzeichnung und liefert die Ereignisse des aktuellen Threads.
pub(crate) fn take() -> Vec<String> {
    PUFFER.with(|p| p.borrow_mut().take().unwrap_or_default())
}
