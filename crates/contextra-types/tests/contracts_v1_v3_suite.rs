//! Test-Suite für die Verträge V1–V3 (`B-103`, `D-207`, `D-209`, `D-211`).
#![allow(clippy::expect_used)] // Test-Assertions in Integrationstest-Suite (B-105).

use contextra_types::{
    CommitLane, CommitSeq, DekId, DeploymentProfile, IdempotencyKey, KeyVersion, ProfileId,
    WallTrust, GROUP_MAX_ITEMS, GROUP_WINDOW_US_MAX, INLINE_VALUE_MAX, IO_ALIGN,
    OFFLINE_PII_GRACE_DAYS_BASE, OFFLINE_PII_GRACE_DAYS_REGULATED, PURGE_DEADLINE_HOURS_BASE,
    PURGE_DEADLINE_HOURS_REGULATED, RELOCATE_DEAD_RATIO_BPS, RELOCATE_PRESSURE_DEAD_RATIO_BPS,
    SCRUB_INTERVAL_DAYS_BASE, SCRUB_INTERVAL_DAYS_EDGE, SCRUB_INTERVAL_DAYS_MICRO,
    SCRUB_INTERVAL_DAYS_REGULATED, SCRUB_RATE_MIB_S_BASE, SCRUB_RATE_MIB_S_EDGE,
    SCRUB_RATE_MIB_S_MICRO, SCRUB_RATE_MIB_S_REGULATED, SNAPSHOT_LEASE_SECS,
    SPACE_PRESSURE_FREE_PCT, TOMBSTONE_COMPACT_DENSITY_BPS,
};

const _: () = {
    assert!(IO_ALIGN == 4_096);
    assert!(INLINE_VALUE_MAX == 128);
    assert!(GROUP_WINDOW_US_MAX == 250);
    assert!(GROUP_MAX_ITEMS == 16);
    assert!(SNAPSHOT_LEASE_SECS == 30);
    assert!(RELOCATE_DEAD_RATIO_BPS == 5_000);
    assert!(PURGE_DEADLINE_HOURS_REGULATED == 24);
    assert!(PURGE_DEADLINE_HOURS_BASE == 168);
    assert!(OFFLINE_PII_GRACE_DAYS_REGULATED == 0);
    assert!(OFFLINE_PII_GRACE_DAYS_BASE == 7);
    assert!(TOMBSTONE_COMPACT_DENSITY_BPS == 2_000);
    assert!(RELOCATE_PRESSURE_DEAD_RATIO_BPS == 2_500);
    assert!(SPACE_PRESSURE_FREE_PCT == 15);
    assert!(SCRUB_INTERVAL_DAYS_MICRO == 30);
    assert!(SCRUB_INTERVAL_DAYS_EDGE == 14);
    assert!(SCRUB_INTERVAL_DAYS_BASE == 14);
    assert!(SCRUB_INTERVAL_DAYS_REGULATED == 7);
    assert!(SCRUB_RATE_MIB_S_MICRO == 2);
    assert!(SCRUB_RATE_MIB_S_EDGE == 8);
    assert!(SCRUB_RATE_MIB_S_BASE == 32);
    assert!(SCRUB_RATE_MIB_S_REGULATED == 16);
};

#[test]
fn profile_id_roundtrip_und_ablehnung() {
    let cases = [
        (DeploymentProfile::Micro, 1u32),
        (DeploymentProfile::Edge, 2u32),
        (DeploymentProfile::Standard, 3u32),
        (DeploymentProfile::Regulated, 4u32),
    ];

    for (profile, expected_raw) in cases {
        let id = ProfileId::from(profile);
        let raw = u32::from(id);
        assert_eq!(raw, expected_raw);
        let parsed = ProfileId::try_from(raw).expect("gültige ProfileId");
        assert_eq!(parsed, id);
        let back = DeploymentProfile::from(parsed);
        assert_eq!(back, profile);
    }

    assert!(ProfileId::try_from(0).is_err());
    assert!(ProfileId::try_from(5).is_err());
    assert!(ProfileId::try_from(u32::MAX).is_err());
}

#[test]
fn commit_lane_ordnung_und_roundtrip() {
    assert!(CommitLane::P0 < CommitLane::P1);
    assert!(CommitLane::P1 < CommitLane::P2);
    assert!(CommitLane::P2 < CommitLane::P3);

    for (lane, raw) in [
        (CommitLane::P0, 0u8),
        (CommitLane::P1, 1u8),
        (CommitLane::P2, 2u8),
        (CommitLane::P3, 3u8),
    ] {
        assert_eq!(u8::from(lane), raw);
        assert_eq!(CommitLane::try_from(raw).expect("gültige Lane"), lane);
    }

    assert!(CommitLane::try_from(4).is_err());
    assert!(CommitLane::try_from(u8::MAX).is_err());
}

#[test]
fn wall_trust_ordnung_und_roundtrip() {
    assert!(WallTrust::Untrusted < WallTrust::Rtc);
    assert!(WallTrust::Rtc < WallTrust::Synced);

    for (trust, raw) in [
        (WallTrust::Untrusted, 0u8),
        (WallTrust::Rtc, 1u8),
        (WallTrust::Synced, 2u8),
    ] {
        assert_eq!(u8::from(trust), raw);
        assert_eq!(WallTrust::try_from(raw).expect("gültiger WallTrust"), trust);
    }

    assert!(WallTrust::try_from(3).is_err());
    assert!(WallTrust::try_from(u8::MAX).is_err());
}

#[test]
fn idempotency_key_roundtrip() {
    let key = IdempotencyKey {
        id: [0xAB; 16],
        issued_at: CommitSeq::from_wire(42),
    };
    let json = serde_json::to_string(&key).expect("serialisierbar");
    let decoded: IdempotencyKey = serde_json::from_str(&json).expect("deserialisierbar");
    assert_eq!(decoded, key);
}

#[test]
fn dek_id_und_key_version_lehnen_null_ab() {
    assert!(DekId::try_new(0).is_none());
    assert!(DekId::try_from(0).is_err());
    assert!(serde_json::from_str::<DekId>("0").is_err());
    let dek = DekId::try_from(7).expect("ungleich 0");
    assert_eq!(u32::from(dek), 7);

    assert!(KeyVersion::try_new(0).is_none());
    assert!(KeyVersion::try_from(0).is_err());
    assert!(serde_json::from_str::<KeyVersion>("0").is_err());
}

/// `KeyVersion` ist die ändernde `CommitSeq`; der leere Store (`ZERO`) hat keine Version.
#[test]
fn key_version_ist_die_aendernde_commit_seq() {
    let v = KeyVersion::try_from(CommitSeq::from_wire(42)).expect("Commit vorhanden");
    assert_eq!(v.get(), 42);
    assert!(KeyVersion::try_from(CommitSeq::ZERO).is_err());
}
