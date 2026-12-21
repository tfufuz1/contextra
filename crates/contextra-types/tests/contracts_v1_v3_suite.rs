//! Test-Suite für die Verträge V1–V3 (`B-103`, `D-207`, `D-209`, `D-211`).
#![allow(clippy::expect_used)] // Test-Assertions in Integrationstest-Suite (B-105).

use contextra_types::{
    CommitLane, CommitSeq, DeploymentProfile, IdempotencyKey, ProfileId, WallTrust,
    GROUP_MAX_ITEMS, GROUP_WINDOW_US_MAX, INLINE_VALUE_MAX, IO_ALIGN, OFFLINE_PII_GRACE_DAYS_BASE,
    OFFLINE_PII_GRACE_DAYS_REGULATED, PURGE_DEADLINE_HOURS_BASE, PURGE_DEADLINE_HOURS_REGULATED,
    RELOCATE_DEAD_RATIO_BPS, SNAPSHOT_LEASE_SECS,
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
