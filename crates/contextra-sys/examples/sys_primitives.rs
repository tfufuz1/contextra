//! Beispiel für die autarke Verwendung von `contextra-sys` (Ring 0 System-Insel).
//!
//! Zeigt dauerhaftes Schreiben samt Verzeichnis-Sync und FD-Ressourcenlimits.

use contextra_sys::{ensure_fd_limit, sync_dir, write_all_durable};
use std::fs::OpenOptions;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== contextra-sys autarkes Anwendungsbeispiel ===");

    // 1. FD-Ressourcenlimits prüfen/anpassen
    let fd_ok = ensure_fd_limit(256);
    println!("FD-Limit >= 256 sichergestellt: {}", fd_ok);

    // 2. Haltbares Schreiben und Flush auf Datenträger (Durability)
    let temp_dir = std::env::temp_dir();
    let file_path = temp_dir.join(format!("contextra_sys_example_{}.dat", std::process::id()));

    {
        let mut file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&file_path)?;

        let payload = b"Beispieldaten fuer contextra-sys Baukasten";
        write_all_durable(&mut file, payload)?;
        sync_dir(&temp_dir)?;
        println!(
            "Daten geschrieben und haltbar gesichert ({} Bytes)",
            payload.len()
        );
    }

    // Aufräumen
    let _ = std::fs::remove_file(file_path);
    println!("Beispiel erfolgreich abgeschlossen.");
    Ok(())
}
