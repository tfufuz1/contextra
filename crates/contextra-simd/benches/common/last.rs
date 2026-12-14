//! Lastprüfung für Messläufe (PLAN Schritt 7, `F4.1`, `D-38`): Ein Messwert zählt nur, wenn die
//! mittlere Last der letzten Minute unter 1 je logischem Kern liegt. Lässt sie sich nicht lesen,
//! ist der Lauf ebenfalls ungültig.

/// Prüft den Inhalt von `/proc/loadavg`; `Err` enthält die Begründung.
pub fn pruefe_last(loadavg: &str, kerne: usize) -> Result<(), String> {
    let erstes = loadavg.split_whitespace().next().unwrap_or("");
    let last: f64 = erstes
        .parse()
        .map_err(|e| format!("Last nicht lesbar ({erstes:?}): {e}"))?;
    if last < kerne as f64 {
        Ok(())
    } else {
        Err(format!(
            "Last {last} bei {kerne} Kernen, erlaubt ist unter 1 je Kern"
        ))
    }
}
