//! Führt die Architekturprüfungen gegen das echte Workspace aus. Ohne diese Datei würden die
//! Prüfungen in keiner Pipeline laufen (Spezifikation N1).

use contextra_arch_tests::{
    check_capabilities, check_d93_expect_reasons, check_d94_seq_rules, check_layering,
    check_osrng_allowlist, check_store_env_injection, check_sync_ausserhalb_sys, check_unsafe,
    load_crates, OSRNG_ALLOWLIST, SYNC_AUSNAHMEN,
};
use std::path::PathBuf;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
}

#[test]
fn ring_regeln_gelten() -> Result<(), String> {
    let crates = load_crates(&workspace_root())?;
    let violations = check_layering(&crates);
    assert!(
        violations.is_empty(),
        "Ring-Verstöße:\n{}",
        violations.join("\n")
    );
    Ok(())
}

#[test]
fn unsafe_nur_in_inseln() -> Result<(), String> {
    let root = workspace_root();
    let crates = load_crates(&root)?;
    let violations = check_unsafe(&root, &crates);
    assert!(
        violations.is_empty(),
        "Unsafe-Verstöße:\n{}",
        violations.join("\n")
    );
    Ok(())
}

#[test]
fn capabilities_kanten_gelten() -> Result<(), String> {
    let root = workspace_root();
    let crates = load_crates(&root)?;
    let violations = check_capabilities(&root, &crates)?;
    assert!(
        violations.is_empty(),
        "Capabilities-Verstöße:\n{}",
        violations.join("\n")
    );
    Ok(())
}

#[test]
fn d93_expect_kategorien_gelten() -> Result<(), String> {
    let root = workspace_root();
    let crates = load_crates(&root)?;
    let violations = check_d93_expect_reasons(&root, &crates);
    assert!(
        violations.is_empty(),
        "D-93 Expect-Verstöße:\n{}",
        violations.join("\n")
    );
    Ok(())
}

#[test]
fn d94_from_wire_allowlist_gilt() -> Result<(), String> {
    let root = workspace_root();
    let crates = load_crates(&root)?;
    let (part1, _) = check_d94_seq_rules(&root, &crates);
    assert!(
        part1.is_empty(),
        "D-94 Teil 1 Verstöße:\n{}",
        part1.join("\n")
    );
    Ok(())
}

#[test]
#[ignore = "V1: S-0 D-94 — Scanner-Treffer (Stand B-16, verifiziert): store memtable.rs, lsm/recovery.rs, lsm/ops/compaction.rs, lsm/actor.rs, wal/mfw5.rs, sstable/reader.rs, txn/pins.rs, txn/buffer.rs; text inverted/index_struct.rs, erasure.rs. Einträge B-503…B-510 (store), B-401/B-402 (text). Das Ausgangsbeispiel insert.rs/export.rs/builder_exec.rs existiert nicht mehr."]
fn v0_red_d94_kein_u64_max_in_seq_pfad() -> Result<(), String> {
    let root = workspace_root();
    let crates = load_crates(&root)?;
    let (_, part2) = check_d94_seq_rules(&root, &crates);
    assert!(
        part2.is_empty(),
        "D-94 Teil 2 Verstöße:\n{}",
        part2.join("\n")
    );
    Ok(())
}

#[test]
fn st15_store_umgebung_nur_injiziert() -> Result<(), String> {
    let root = workspace_root();
    let crates = load_crates(&root)?;
    let violations = check_store_env_injection(&root, &crates);
    assert!(
        violations.is_empty(),
        "ST-15 Verstöße:\n{}",
        violations.join("\n")
    );
    Ok(())
}

#[test]
fn wp1_abgeschlossene_entfernungen_bleiben_absent() -> Result<(), String> {
    let root = workspace_root();
    let cargo_toml = std::fs::read_to_string(root.join("Cargo.toml"))
        .map_err(|e| format!("Cargo.toml nicht lesbar: {e}"))?;
    for deprecated_crate in [
        "contextra-durable-fs",
        "contextra-db",
        "contextra-infer-onnx",
        "contextra-infer-ollama",
        "contextra-mvcc",
        "contextra-sync",
        "contextra-rank",
    ] {
        assert!(
            !cargo_toml.contains(deprecated_crate),
            "Verworfenes Crate {deprecated_crate} darf nicht in Cargo.toml stehen (WP-1)"
        );
        assert!(
            !root.join("crates").join(deprecated_crate).exists(),
            "Verworfenes Crate-Verzeichnis crates/{deprecated_crate} darf nicht existieren (WP-1)"
        );
    }

    for deprecated_path in [
        "crates/contextra-vector/src/diskann",
        "crates/contextra-sys/src/mlock.rs",
        "crates/contextra-ports/src/license.rs",
        "crates/contextra-ports/src/plugin.rs",
        // ports PLAN Schritt 3 (F1.8): LLM-Ports entfallen (D-61, W-131).
        "crates/contextra-ports/src/query_rewriter.rs",
        "crates/contextra-ports/src/report_signer.rs",
        "crates/contextra-crypto/src/wal_crypto.rs",
        "crates/contextra-crypto/src/wal_completeness.rs",
        "crates/contextra-crypto/tests/wal_completeness_tests.rs",
    ] {
        assert!(
            !root.join(deprecated_path).exists(),
            "Verworfener Pfad {deprecated_path} darf nicht existieren (WP-1)"
        );
    }
    Ok(())
}

/// `contextra-ports` PLAN Schritt 5 (F1.5): kein Port trägt `ConfigFingerprint` in seiner Signatur;
/// der Typ entfällt danach in `contextra-types`.
#[test]
fn f15_ports_ohne_config_fingerprint() -> Result<(), String> {
    let src = workspace_root().join("crates/contextra-ports/src");
    let mut treffer = Vec::new();
    let mut stapel = vec![src];
    while let Some(dir) = stapel.pop() {
        let eintraege =
            std::fs::read_dir(&dir).map_err(|e| format!("{} nicht lesbar: {e}", dir.display()))?;
        for eintrag in eintraege {
            let pfad = eintrag.map_err(|e| e.to_string())?.path();
            if pfad.is_dir() {
                stapel.push(pfad);
            } else if pfad.extension().is_some_and(|x| x == "rs") {
                let inhalt = std::fs::read_to_string(&pfad).map_err(|e| e.to_string())?;
                if inhalt.contains("ConfigFingerprint") {
                    treffer.push(pfad.display().to_string());
                }
            }
        }
    }
    if treffer.is_empty() {
        Ok(())
    } else {
        Err(format!("ConfigFingerprint in ports (F1.5): {treffer:?}"))
    }
}

/// `contextra-ingest` PLAN Schritt 6 (IG-10, IG-11): ein Chunker-Baum ohne Nicht-1.0-Strategien,
/// ein ZIP-Leser, keine `#[path]`-Umleitung.
#[test]
fn ig10_ingest_rueckbau_bleibt_absent() -> Result<(), String> {
    let root = workspace_root();
    let ingest = root.join("crates/contextra-ingest");
    for path in [
        "src/chunking/stubs.rs",
        "src/chunking/fallback.rs",
        "src/chunking/tabular",
        "src/chunking/structured",
        "tests/ole_support",
        "tests/chunk_tabular_tests.rs",
        "tests/chunk_structured_tests.rs",
        "MODULE.md",
    ] {
        assert!(
            !ingest.join(path).exists(),
            "Entfernter Pfad contextra-ingest/{path} darf nicht existieren (IG-10)"
        );
    }
    let mut stack = vec![ingest.join("src")];
    while let Some(dir) = stack.pop() {
        let entries =
            std::fs::read_dir(&dir).map_err(|e| format!("{} nicht lesbar: {e}", dir.display()))?;
        for entry in entries {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let text = std::fs::read_to_string(&path)
                .map_err(|e| format!("{} nicht lesbar: {e}", path.display()))?;
            for symbol in [
                "#[path",
                "SafeZipReader",
                "FallbackChunker",
                "TabularChunker",
                "StructuredChunker",
                "ChunkStrategy::Tabular",
                "ChunkStrategy::Structured",
            ] {
                assert!(
                    !text.contains(symbol),
                    "{symbol} in {} (IG-10)",
                    path.display()
                );
            }
        }
    }
    Ok(())
}

/// SPEC R-3, `contextra-crypto` PLAN Schritt 8: `OsRng` nur für Schlüsselmaterial in der Allowlist.
#[test]
fn r3_osrng_nur_in_allowlist() -> Result<(), String> {
    let root = workspace_root();
    let crates = load_crates(&root)?;
    let violations = check_osrng_allowlist(&root, &crates, OSRNG_ALLOWLIST);
    assert!(
        violations.is_empty(),
        "R-3 Verstöße:\n{}",
        violations.join("\n")
    );
    Ok(())
}

#[test]
fn d109_kein_sync_all_ausserhalb_sys() -> Result<(), String> {
    let root = workspace_root();
    let crates = load_crates(&root)?;
    let violations = check_sync_ausserhalb_sys(&root, &crates, SYNC_AUSNAHMEN);
    assert!(
        violations.is_empty(),
        "D-109 Verstöße:\n{}",
        violations.join("\n")
    );
    Ok(())
}

/// Schritt 2 von `crates/contextra-ports/PLAN.md` (`F1.3`): Testcode verlässt das Ring-0-Crate.
/// Keine Test-Features in `contextra-ports`, und die Vertragsmodule liegen in `contextra-testkit`.
#[test]
fn ports_ohne_testfeatures_und_vertragsmodule() -> Result<(), String> {
    let root = workspace_root();
    let ports = root.join("crates").join("contextra-ports");
    let cargo_toml = std::fs::read_to_string(ports.join("Cargo.toml"))
        .map_err(|e| format!("Cargo.toml nicht lesbar: {e}"))?;
    assert!(
        !cargo_toml.contains("[features]"),
        "contextra-ports darf keinen [features]-Abschnitt haben (PLAN Schritt 2, I-PORT-3)"
    );
    for verschoben in ["conformance.rs", "contract_tests.rs", "seal.rs"] {
        assert!(
            !ports.join("src").join(verschoben).exists(),
            "src/{verschoben} gehört nach contextra-testkit::contract (PLAN Schritt 2)"
        );
    }
    assert!(
        root.join("crates/contextra-testkit/src/contract/mod.rs")
            .exists(),
        "contextra-testkit::contract fehlt (PLAN Schritt 2)"
    );
    Ok(())
}

#[test]
fn r2_schluesseltypen_ohne_clone_default_serialize() {
    let violations = contextra_arch_tests::check_schluesseltypen(&workspace_root());
    assert!(
        violations.is_empty(),
        "R-2 Verstöße:\n{}",
        violations.join("\n")
    );
}

/// R-12: Das Gate muss auf einem absichtlich verletzenden Quelltext rot werden.
#[test]
fn r2_gate_erkennt_verstoesse() {
    use contextra_arch_tests::check_schluesseltyp_quelle as pruefe;
    let schlecht = "#[derive(Clone, Debug)]\npub struct Geheim(u8);\nimpl Default for Geheim { fn default() -> Self { Self(0) } }";
    let v = pruefe(schlecht, "Geheim");
    assert!(v.iter().any(|m| m.contains("derive(Clone)")), "{v:?}");
    assert!(v.iter().any(|m| m.contains("derive(Debug)")), "{v:?}");
    assert!(v.iter().any(|m| m.contains("impl Default")), "{v:?}");
    let gut = "pub struct Geheim(u8);\nimpl std::fmt::Debug for Geheim { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(\"x\") } }";
    assert!(pruefe(gut, "Geheim").is_empty());
}

/// VEC-WP-01: kein `#[allow]` im Produktionscode von `contextra-vector`.
#[test]
fn vec_wp01_kein_allow_im_produktionscode() {
    let v =
        contextra_arch_tests::check_kein_allow(&workspace_root(), "crates/contextra-vector/src");
    assert!(v.is_empty(), "allow-Verstöße:\n{}", v.join("\n"));
}

/// R-12: Das Allow-Gate wird auf einem absichtlich verletzenden Quelltext rot.
#[test]
fn vec_wp01_allow_gate_erkennt_verstoesse() {
    use contextra_arch_tests::check_allow_quelle as pruefe;
    let schlecht =
        "#![allow(dead_code)]\nfn a() {}\n#[allow(clippy::too_many_arguments)]\nfn b() {}\n";
    assert_eq!(pruefe(schlecht), vec![1, 3]);
    let gut =
        "fn a() {}\n#[cfg(test)]\n#[allow(clippy::unwrap_used)]\nmod tests;\n// #[allow(x)]\n";
    assert!(pruefe(gut).is_empty());
}

/// VEC-WP-10: `contextra-vector` definiert keine eigenen Port-Typen. Die Liste schrumpft je Teilschritt.
const VEC_PORT_AUSSTEHEND: &[&str] = &[];

#[test]
fn vec_wp10_no_local_port_types() {
    let v = contextra_arch_tests::check_vec_port_typen(&workspace_root(), VEC_PORT_AUSSTEHEND);
    assert!(v.is_empty(), "Port-Typ-Verstöße:\n{}", v.join("\n"));
}

/// R-12: Das Gate erkennt lokale Definitionen und ignoriert Namensverlängerungen.
#[test]
fn vec_wp10_port_typ_gate_erkennt_verstoesse() {
    use contextra_arch_tests::{check_port_typ_quelle as pruefe, VEC_PORT_TYPEN};
    let schlecht = "pub trait Clock: Send {\n}\npub struct DocId(pub u64);\nstruct TxId;\n";
    assert_eq!(pruefe(schlecht, VEC_PORT_TYPEN).len(), 3);
    let gut = "pub use contextra_ports::Clock;\npub struct ClockGuard;\nstruct DocIdMap {}\n";
    assert!(pruefe(gut, VEC_PORT_TYPEN).is_empty());
}

/// VEC-WP-11: `contextra-vector/src` ist synchron (kein `async fn`, `.await`, `block_on`).
#[test]
fn vec_wp11_kein_async_im_kern() {
    let v =
        contextra_arch_tests::check_kein_async(&workspace_root(), "crates/contextra-vector/src");
    assert!(v.is_empty(), "async-Verstöße:\n{}", v.join("\n"));
}

/// R-12: Das Async-Gate wird auf einem absichtlich verletzenden Quelltext rot.
#[test]
fn vec_wp11_async_gate_erkennt_verstoesse() {
    use contextra_arch_tests::check_async_quelle as pruefe;
    let schlecht = "async fn a() {}\nfn b() { x.await; }\nfn c() { block_on(f()); }\n";
    assert_eq!(pruefe(schlecht), vec![1, 2, 3]);
    let gut = "fn a() {}\n// .await im Kommentar\nfn asyncish() {}\n";
    assert!(pruefe(gut).is_empty());
}

/// `PS §6.2` (`PS-F03`): Es gibt genau einen Analyzer, den aus `contextra-text`. Die Engine
/// zerlegt Text nicht selbst.
#[test]
#[allow(clippy::panic)]
fn engine_hat_keinen_zweiten_tokenizer() {
    let mut offen = vec![workspace_root().join("crates/contextra-engine/src")];
    let mut funde = Vec::new();
    while let Some(dir) = offen.pop() {
        for entry in std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{dir:?}: {e}")) {
            let path = entry.unwrap_or_else(|e| panic!("{dir:?}: {e}")).path();
            if path.is_dir() {
                offen.push(path);
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
            if ["fn tokenize", "to_lowercase", "is_alphanumeric()"]
                .iter()
                .any(|muster| text.contains(muster))
            {
                funde.push(path);
            }
        }
    }
    assert!(
        funde.is_empty(),
        "eigene Textzerlegung in der Engine: {funde:?}"
    );
}

/// `B-1060`: Die Messprobe darf kein Manifest weiterreichen oder einschalten, sonst gelangt sie
/// in den Release-Baum. Erlaubt ist allein die Definition in `contextra-store`.
#[test]
fn b1060_messprobe_wird_nirgends_eingeschaltet() -> Result<(), String> {
    const PROBE: &str = "exp1-sst-only-probe";
    let root = workspace_root();
    let mut manifests = vec![root.join("Cargo.toml")];
    for dir in ["crates", "benchmarks"] {
        let entries = std::fs::read_dir(root.join(dir)).map_err(|e| format!("{dir}: {e}"))?;
        for entry in entries {
            let manifest = entry
                .map_err(|e| format!("{dir}: {e}"))?
                .path()
                .join("Cargo.toml");
            if manifest.exists() {
                manifests.push(manifest);
            }
        }
    }
    let definition = format!("{PROBE} = []");
    let mut definitions = 0usize;
    for manifest in manifests {
        let text = std::fs::read_to_string(&manifest)
            .map_err(|e| format!("{}: {e}", manifest.display()))?;
        for line in text.lines().map(str::trim) {
            if line.starts_with('#') || !line.contains(PROBE) {
                continue;
            }
            assert!(
                line == definition && manifest.ends_with("contextra-store/Cargo.toml"),
                "{}: {PROBE} darf nirgends eingeschaltet werden: {line}",
                manifest.display()
            );
            definitions += 1;
        }
    }
    assert_eq!(definitions, 1, "Definition von {PROBE} fehlt");
    Ok(())
}
