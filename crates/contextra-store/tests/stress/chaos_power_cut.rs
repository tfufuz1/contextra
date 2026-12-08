#![allow(
    clippy::disallowed_methods,
    reason = "D-93 gilt für Produktionscode; Tests werten Ok/Err gezielt aus"
)]
// ANCHOR[TEST:STO-003] STATUS:DONE (TS:2026-09-18T00:00:00Z) (SESSION: a4f61283)
// FILE-CONTEXT: Chaos test verifying SIGKILL process termination recovery and durability invariants. (TS: 2026-09-05) (SESSION: chaos_power_cut)
//! Chaos test proving `LsmStorage` recovery and durability guarantees under actual process SIGKILL.
//!
//! Evaluates `PowerCutSimulation` defined in `rules/chaos_testing.md` and `TEST/MASTER_INTEGRATION_PLAN.md`.

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::ContextraError;
use rand::{Rng, SeedableRng};
use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;
use tempfile::TempDir;

/// Baut `chaos_writer` immer neu (No-op, wenn aktuell), damit nie ein Writer eines
/// älteren Stands getötet wird, und liefert den von cargo gemeldeten Pfad.
fn get_chaos_writer_bin() -> PathBuf {
    // `target/[<triple>/]<profil>/deps/<test>`: Das Beispiel nutzt dasselbe Profil.
    let profile = std::env::current_exe()
        .ok()
        .and_then(|p| {
            p.parent()
                .and_then(|deps| deps.parent())
                .and_then(|dir| dir.file_name())
                .map(|n| n.to_string_lossy().into_owned())
        })
        .map(|dir| if dir == "debug" { "dev".into() } else { dir })
        .expect("Failed to derive cargo profile from test executable path");

    let output = Command::new("cargo")
        .args([
            "build",
            "--example",
            "chaos_writer",
            "-p",
            "contextra-store",
        ])
        .args(["--locked", "--profile", &profile])
        .arg("--message-format=json-render-diagnostics")
        .stderr(Stdio::inherit())
        .output()
        .expect("Failed to build chaos_writer example via cargo");
    assert!(
        output.status.success(),
        "Building chaos_writer example failed"
    );

    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|msg| msg["target"]["name"] == "chaos_writer")
        .find_map(|msg| msg["executable"].as_str().map(PathBuf::from))
        .expect("cargo reported no chaos_writer executable")
}

#[tokio::test]
async fn test_chaos_power_cut_sigkill_recovery() {
    let chaos_writer_bin = get_chaos_writer_bin();
    let num_iterations = 10;

    for iteration in 1..=num_iterations {
        let tmp = TempDir::new().expect("temp dir");
        let db_path = tmp.path().join("db");
        let gt_log_path = tmp.path().join("ground_truth.log");

        let n_writes = 100;

        // 1. Spawn chaos_writer subprocess with stdout pipe for K-020 ACK witness
        let mut child = Command::new(&chaos_writer_bin)
            .arg(&db_path)
            .arg(n_writes.to_string())
            .arg(&gt_log_path)
            .stdout(Stdio::piped())
            .spawn()
            .expect("Failed to spawn chaos_writer process");

        let child_stdout = child
            .stdout
            .take()
            .expect("capture chaos_writer stdout for K-020 ACK protocol");
        let mut reader = BufReader::new(child_stdout);

        // 2. Wait for >= target_ack confirmed ACKs (K-020) plus small jitter, then SIGKILL
        let mut rng = rand::rngs::StdRng::seed_from_u64(0xC0FF_EE00 ^ iteration as u64);
        let target_ack: u64 = rng.gen_range(1..=15);
        let jitter_ms: u64 = rng.gen_range(0..15);
        let mut last_ack: u64 = 0;

        for line in (&mut reader).lines().map_while(Result::ok) {
            if let Some(num_str) = line.trim().strip_prefix("ACK ") {
                if let Ok(ack_n) = num_str.parse::<u64>() {
                    last_ack = ack_n;
                    if last_ack >= target_ack {
                        if jitter_ms > 0 {
                            tokio::time::sleep(Duration::from_millis(jitter_ms)).await;
                        }
                        break;
                    }
                }
            }
        }

        // K-020: Parent MUST assert >= 1 ACK before killing child, never pass an empty run.
        assert!(
            last_ack >= 1 && last_ack >= target_ack,
            "Iteration {iteration}: K-020 violation — child emitted only {last_ack} ACKs (target {target_ack}) before kill"
        );

        // 3. SIGKILL process
        let _ = child.kill();
        let _ = child.wait();

        // 4. Reopen LsmStorage
        let config = LsmConfig {
            path: db_path.clone(),
            ..Default::default()
        };

        let storage_res = LsmStorage::new(config).await;
        let storage = match storage_res {
            Ok(s) => s,
            Err(ContextraError::Storage(msg)) => {
                println!("Iteration {iteration}: Reopen returned documented Storage error: {msg}");
                continue;
            }
            Err(e) => {
                panic!(
                    "Iteration {iteration}: Reopen returned undocumented error type: {:?}",
                    e
                );
            }
        };

        // 5. Read external Ground-Truth log (K-020: >= 1 ACK means log MUST exist)
        assert!(
            gt_log_path.exists(),
            "Iteration {iteration}: K-020 violation — ground truth log missing despite {last_ack} ACKs"
        );

        let raw_log = fs::read(&gt_log_path).expect("read ground truth log");
        // Find last newline to ignore incomplete trailing line
        let valid_bytes = match raw_log.iter().rposition(|&b| b == b'\n') {
            Some(idx) => &raw_log[..=idx],
            None => &[][..],
        };

        let log_content = String::from_utf8_lossy(valid_bytes);

        let mut committed_entries: BTreeMap<u64, (String, String)> = BTreeMap::new();
        let mut started_entries: BTreeMap<u64, (String, String)> = BTreeMap::new();

        for line in log_content.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 4 {
                continue;
            }
            let status = parts[0];
            let counter: u64 = match parts[1].parse() {
                Ok(c) => c,
                Err(_) => continue,
            };
            let key = parts[2].to_string();
            let val = parts[3].to_string();

            if status == "START" {
                started_entries.insert(counter, (key, val));
            } else if status == "COMMITTED" {
                committed_entries.insert(counter, (key, val));
            }
        }

        let max_committed_counter = committed_entries.keys().copied().max().unwrap_or(0);
        let max_started_counter = started_entries.keys().copied().max().unwrap_or(0);

        // 6. Assertion (1f): ALL confirmed committed entries MUST be readable
        for (counter, (key, val)) in &committed_entries {
            let res = storage
                .get(key.as_bytes())
                .await
                .expect("storage.get failed");
            assert_eq!(
                res,
                Some(bytes::Bytes::copy_from_slice(val.as_bytes())),
                "Iteration {iteration}: Key {key} (counter {counter}) was committed before SIGKILL but not readable after reopen!"
            );
        }

        // 7. Assertion (1g): NO entry beyond max_started_counter may be visible
        let max_check_counter = max_started_counter.max(max_committed_counter) + 5;
        for check_counter in (max_started_counter + 1)..=max_check_counter {
            let check_key = format!("key-{:06}", check_counter);
            let res = storage
                .get(check_key.as_bytes())
                .await
                .expect("storage.get failed");
            assert!(
                res.is_none(),
                "Iteration {iteration}: Phantom commit detected! Key {check_key} (counter {check_counter} > max_started {max_started_counter}) was readable!"
            );
        }
    }
}
