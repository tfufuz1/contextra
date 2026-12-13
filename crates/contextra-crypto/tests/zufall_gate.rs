//! AP3 (CG-05): Produktionscode von `contextra-crypto` nutzt OS-Zufall nur fehlbar
#![allow(clippy::expect_used)]
//! (`zufall::fuellen`), nie `OsRng.fill_bytes(` (paniert bei Entropiefehler).

use std::path::Path;

fn pruefe_datei(pfad: &Path, treffer: &mut Vec<String>) {
    let Ok(text) = std::fs::read_to_string(pfad) else {
        return;
    };
    for (nr, zeile) in text.lines().enumerate() {
        if zeile.contains("OsRng.fill_bytes(") {
            treffer.push(format!("{}:{}", pfad.display(), nr + 1));
        }
    }
}

#[test]
fn kein_paniken_des_os_zufalls_im_produktionscode() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut treffer = Vec::new();
    let eintraege = std::fs::read_dir(&src).expect("src lesbar"); // expect
    for eintrag in eintraege.flatten() {
        pruefe_datei(&eintrag.path(), &mut treffer);
    }
    assert!(
        treffer.is_empty(),
        "OsRng.fill_bytes( gefunden: {treffer:?}"
    );
}
