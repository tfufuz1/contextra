//! Fehlerzweige und Grenzfälle der öffentlichen Schnittstelle: Längenprüfungen, nicht
//! unterstützte Ziele, kanonischer Pfad und `normalize_inplace`.

#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use contextra_simd::{
    batch_dot_u8_i8_x4, batch_dot_u8_u8_x4, canonical_distance_f64, canonical_dot_u8_i8_i32,
    cosine_distance_f32_bytes, cosine_parts_f32_u8_scaled, cosine_parts_u8_u8_scaled,
    cosine_similarity_parts_u8, dot_product_distance_f32_bytes, dot_product_u8,
    euclidean_distance_f32_bytes, euclidean_distance_sq_u8, normalize_inplace, Dispatcher,
    KernelMetric, SimdError, SimdTarget,
};

fn mismatch(left: usize, right: usize) -> SimdError {
    SimdError::DimensionMismatch { left, right }
}

/// Die Ziele, die diese CPU nicht ausführt; mindestens eines gibt es auf jedem Rechner.
fn unsupported_targets() -> Vec<SimdTarget> {
    let foreign = if cfg!(target_arch = "aarch64") {
        SimdTarget::Avx2
    } else {
        SimdTarget::Neon
    };
    vec![foreign]
}

#[test]
fn zu_kurze_byte_puffer_werden_abgelehnt() {
    let a = [1.0f32, 2.0, 3.0];
    let short = [0u8; 11];
    let dispatcher = Dispatcher::auto();
    let results = [
        cosine_distance_f32_bytes(&a, &short),
        euclidean_distance_f32_bytes(&a, &short),
        dot_product_distance_f32_bytes(&a, &short),
        dispatcher.cosine_distance_f32_bytes(&a, &short),
        dispatcher.euclidean_distance_f32_bytes(&a, &short),
        dispatcher.dot_product_distance_f32_bytes(&a, &short),
    ];
    for result in results {
        assert_eq!(result, Err(mismatch(3, 2)));
    }
}

#[test]
fn ungleiche_ganzzahl_vektoren_werden_abgelehnt() {
    let (a, b) = ([1u8; 5], [1u8; 4]);
    assert_eq!(dot_product_u8(&a, &b), Err(mismatch(5, 4)));
    assert_eq!(euclidean_distance_sq_u8(&a, &b), Err(mismatch(5, 4)));
    assert_eq!(
        cosine_similarity_parts_u8(&a, &b).unwrap_err(),
        mismatch(5, 4)
    );
}

#[test]
fn batch_lehnt_jede_abweichende_position_ab_und_laesst_die_ausgabe_stehen() {
    let (q_u8, q_i8) = ([1u8; 8], [1i8; 8]);
    let short = [1u8; 7];
    for position in 0..4 {
        let mut vecs: [&[u8]; 4] = [&q_u8; 4];
        vecs[position] = &short;
        let mut out_u32 = [9u32; 4];
        assert_eq!(
            batch_dot_u8_u8_x4(&q_u8, vecs, &mut out_u32),
            Err(mismatch(8, 7))
        );
        assert_eq!(out_u32, [9; 4]);
        let mut out_i32 = [9i32; 4];
        assert_eq!(
            batch_dot_u8_i8_x4(&q_i8, vecs, &mut out_i32),
            Err(mismatch(8, 7))
        );
        assert_eq!(out_i32, [9; 4]);
    }
}

#[test]
fn nicht_unterstuetztes_ziel_ist_fuer_jede_methode_ein_fehler() {
    let f = [1.0f32; 4];
    let bytes = [0u8; 16];
    let u = [1u8; 4];
    let i = [1i8; 4];
    for target in unsupported_targets() {
        let d = Dispatcher::new(target);
        assert_eq!(d.target(), target);
        let errors = [
            d.cosine_distance(&f, &f).err(),
            d.euclidean_distance(&f, &f).err(),
            d.dot_product_distance(&f, &f).err(),
            d.cosine_distance_f32_bytes(&f, &bytes).err(),
            d.euclidean_distance_f32_bytes(&f, &bytes).err(),
            d.dot_product_distance_f32_bytes(&f, &bytes).err(),
            d.dot_product_u8(&u, &u).err(),
            d.euclidean_distance_sq_u8(&u, &u).err(),
            d.cosine_similarity_parts_u8(&u, &u).err(),
            d.batch_dot_u8_i8_x4(&i, [&u; 4], &mut [0; 4]).err(),
            d.batch_dot_u8_u8_x4(&u, [&u; 4], &mut [0; 4]).err(),
            d.cosine_parts_f32_u8_scaled(&f, &u, &f, &f).err(),
            d.cosine_parts_u8_u8_scaled(&u, &u, &f, &f).err(),
            d.euclidean_distance_sq_f32_u8(&f, &u, &f, &f).err(),
        ];
        for (index, error) in errors.into_iter().enumerate() {
            assert!(
                matches!(error, Some(SimdError::InvalidInput(_))),
                "{target:?}, Methode {index}: {error:?}"
            );
        }
    }
}

#[test]
fn gemischte_kerne_stimmen_ueber_dispatcher_und_freie_funktion() {
    let q = [0.5f32, -1.0, 2.0];
    let (a, b) = ([1u8, 2, 3], [4u8, 5, 6]);
    let (scale, mins) = ([0.5f32; 3], [-1.0f32; 3]);
    let scalar = Dispatcher::scalar();
    assert_eq!(
        cosine_parts_f32_u8_scaled(&q, &a, &scale, &mins),
        scalar
            .cosine_parts_f32_u8_scaled(&q, &a, &scale, &mins)
            .unwrap()
    );
    assert_eq!(
        cosine_parts_u8_u8_scaled(&a, &b, &scale, &mins),
        scalar
            .cosine_parts_u8_u8_scaled(&a, &b, &scale, &mins)
            .unwrap()
    );
}

#[test]
fn kanonische_distanz_je_metrik() {
    let (a, b) = ([3.0f32, 0.0], [0.0f32, 4.0]);
    assert_eq!(canonical_distance_f64(&a, &b, KernelMetric::Euclidean), 5.0);
    assert_eq!(canonical_distance_f64(&a, &b, KernelMetric::Cosine), 1.0);
    assert_eq!(
        canonical_distance_f64(&a, &a, KernelMetric::DotProduct),
        -9.0
    );
    assert_eq!(
        canonical_distance_f64(&a, &[0.0; 2], KernelMetric::Cosine),
        1.0
    );
    assert_eq!(canonical_dot_u8_i8_i32(&[-128, 127], &[255, 2]), -32386);
}

/// B-257: Bei ungleichen Längen rechnen alle Teile über denselben gemeinsamen Anfang.
#[test]
fn kanonische_distanz_nutzt_nur_den_gemeinsamen_anfang() {
    let a = [1.0f32, 2.0, 100.0];
    let b = [1.0f32, 2.0];
    for metric in [
        KernelMetric::Cosine,
        KernelMetric::Euclidean,
        KernelMetric::DotProduct,
    ] {
        let want = canonical_distance_f64(&a[..2], &b, metric);
        assert_eq!(canonical_distance_f64(&a, &b, metric), want, "{metric:?}");
        assert_eq!(canonical_distance_f64(&b, &a, metric), want, "{metric:?}");
    }
}

/// B-258: Die Norm darf weder überlaufen noch verschwinden.
#[test]
fn normalize_inplace_traegt_sehr_grosse_und_sehr_kleine_betraege() {
    for magnitude in [1.0e-30f32, 1.0, 3.0e30] {
        let mut v = [magnitude * 3.0, magnitude * 4.0];
        normalize_inplace(&mut v);
        assert!(
            (v[0] - 0.6).abs() < 1e-6 && (v[1] - 0.8).abs() < 1e-6,
            "{magnitude}: {v:?}"
        );
    }
    let mut zero = [0.0f32; 3];
    normalize_inplace(&mut zero);
    assert_eq!(zero, [0.0; 3]);
}

#[test]
fn fehlertexte_nennen_die_ursache() {
    assert_eq!(
        mismatch(3, 2).to_string(),
        "dimension mismatch: left=3, right=2"
    );
    assert_eq!(SimdError::InvalidInput("x").to_string(), "invalid input: x");
    assert_eq!(
        SimdError::UnsupportedMetric.to_string(),
        "unsupported metric"
    );
}
