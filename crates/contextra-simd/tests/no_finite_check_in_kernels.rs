//! Gate (PLAN.md Schritt 1, `F1.3`): Die **Distanz**kernels (`src/kernels/`) und der Dispatch
//! (`src/dispatch.rs`) enthalten keine NaN/Inf-Prüfung. Die fused Eingangsgrenzen-Prüfung
//! (`B-252`, Exponentenmaske `0x7F80_0000` + L2-Norm in einem Durchlauf) liegt bewusst in einem
//! eigenen Modul `src/validate.rs` und wird nur an der Einfügegrenze in `contextra-vector`
//! gerufen; Distanzkernels setzen weiter endliche Eingaben voraus.
//! Rot, solange Endlichkeitsprüfungen in `src/kernels` oder `src/dispatch.rs` stehen.

use std::fs;
use std::path::{Path, PathBuf};

const VERBOTEN: &[&str] = &[
    "all_finite",
    "non_finite_bit",
    "F32_EXP_MASK",
    "is_nan",
    "is_finite",
];

fn rs_dateien(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(eintraege) = fs::read_dir(dir) else {
        return;
    };
    for e in eintraege.flatten() {
        let p = e.path();
        if p.is_dir() {
            rs_dateien(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

#[test]
fn kernels_und_dispatch_pruefen_nicht_auf_nan_inf() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut dateien = vec![src.join("dispatch.rs")];
    rs_dateien(&src.join("kernels"), &mut dateien);
    let mut treffer = Vec::new();
    for d in &dateien {
        let text = match fs::read_to_string(d) {
            Ok(t) => t,
            Err(e) => {
                treffer.push(format!("{} nicht lesbar: {e}", d.display()));
                continue;
            }
        };
        for (i, z) in text.lines().enumerate() {
            if VERBOTEN.iter().any(|v| z.contains(v)) {
                treffer.push(format!("{}:{}: {}", d.display(), i + 1, z.trim()));
            }
        }
    }
    assert!(
        treffer.is_empty(),
        "NaN/Inf-Prüfung in Kernels/Dispatch:\n{}",
        treffer.join("\n")
    );
}
