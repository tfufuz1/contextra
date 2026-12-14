//! Selbsttest der Lastprüfung von `simd_bench`.

#[path = "../benches/common/last.rs"]
mod last;

use last::pruefe_last;

#[test]
fn last_unter_schwelle_ist_gueltig() {
    assert!(pruefe_last("7.99 3.0 2.0 1/100 1", 8).is_ok());
}

#[test]
fn last_ab_schwelle_ist_ungueltig() {
    assert!(pruefe_last("8.00 3.0 2.0 1/100 1", 8).is_err());
}

#[test]
fn unlesbare_last_ist_ungueltig() {
    assert!(pruefe_last("", 8).is_err());
    assert!(pruefe_last("x y z", 8).is_err());
}
