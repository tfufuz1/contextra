#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! Golden-Tests des JSON-Drahtformats der Kennungen (INV-FORMAT-1).
//!
//! Seit types `F1.5` (`D-126`) ohne `bincode`: Kennungen serialisieren als JSON-Zahl.

use contextra_types::{DocId, TenantId, TxId};

#[test]
fn test_doc_id_wire_golden_bytes() {
    let doc_id = DocId::from(0x0123_4567_89AB_CDEF_u64);
    let json = serde_json::to_string(&doc_id).expect("Serialisierung");
    assert_eq!(json, "81985529216486895");
    let zurueck: DocId = serde_json::from_str(&json).expect("Deserialisierung");
    assert_eq!(zurueck, doc_id);
}

#[test]
fn test_tx_id_wire_golden_bytes() {
    let tx_id = TxId::new(42);
    let json = serde_json::to_string(&tx_id).expect("Serialisierung");
    assert_eq!(json, "42");
    let zurueck: TxId = serde_json::from_str(&json).expect("Deserialisierung");
    assert_eq!(zurueck, tx_id);
}

#[test]
fn test_tenant_id_wire_golden_bytes() {
    let tenant_id = TenantId::try_new(100).expect("gültiger Tenant");
    let json = serde_json::to_string(&tenant_id).expect("Serialisierung");
    assert_eq!(json, "100");
    let zurueck: TenantId = serde_json::from_str(&json).expect("Deserialisierung");
    assert_eq!(zurueck, tenant_id);
}
