//! Harter Abbruch eines Schreibprozesses für die Messung des Wiederanlaufs (`B-1061`).

use std::io::{BufRead, BufReader};
use std::os::unix::process::ExitStatusExt;
use std::process::{Command, Stdio};

/// Zeile, mit der der Schreibprozess meldet, dass alle Commits dauerhaft sind.
pub const READY: &str = "READY";

const SIGKILL: i32 = 9;

/// Startet `writer`, wartet auf [`READY`] und beendet ihn mit `SIGKILL`.
///
/// # Errors
///
/// Der Prozess startet nicht, endet vor [`READY`] oder stirbt nicht durch `SIGKILL`.
pub fn run_until_ready_then_sigkill(writer: &mut Command) -> Result<(), String> {
    let mut child = writer
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Schreibprozess starten: {e}"))?;
    let mut line = String::new();
    let read = match child.stdout.take() {
        Some(stdout) => BufReader::new(stdout)
            .read_line(&mut line)
            .map_err(|e| format!("Schreibprozess lesen: {e}")),
        None => Err("Schreibprozess ohne stdout".to_string()),
    };
    child.kill().map_err(|e| format!("SIGKILL: {e}"))?;
    let status = child.wait().map_err(|e| format!("wait: {e}"))?;
    read?;
    if line.trim_end() != READY {
        return Err(format!("Schreibprozess nicht bereit ({status}): `{line}`"));
    }
    if status.signal() != Some(SIGKILL) {
        return Err(format!(
            "Schreibprozess nicht durch SIGKILL beendet: {status}"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell(script: &str) -> Command {
        let mut command = Command::new("sh");
        command.arg("-c").arg(script);
        command
    }

    #[test]
    fn nur_ein_bereiter_prozess_wird_als_abgeschossen_gewertet() {
        assert_eq!(
            run_until_ready_then_sigkill(&mut shell("echo READY; exec sleep 30")),
            Ok(())
        );
        assert!(run_until_ready_then_sigkill(&mut shell("exit 0")).is_err());
        assert!(run_until_ready_then_sigkill(&mut shell("echo NOCH-NICHT")).is_err());
    }
}
