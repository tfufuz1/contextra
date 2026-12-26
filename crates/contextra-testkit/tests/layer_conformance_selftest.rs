//! Selbsttest der Konformanzsuite: korrekte Schicht grün, jeder Defekt rot.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use contextra_testkit::assert_layer_conformance;
use contextra_testkit::conformance::erasure_layer as suite;
use contextra_testkit::conformance::ConformanceResult;
use contextra_testkit::erasure_mocks::{Defect, MockLayerFixture};

assert_layer_conformance!(MockLayerFixture);

macro_rules! red {
    ($name:ident, $case:ident, $defect:ident, $expected:literal) => {
        #[tokio::test]
        async fn $name() {
            let result: ConformanceResult =
                suite::$case(|vfs| MockLayerFixture::with_defect(vfs, Defect::$defect)).await;
            let failure = result.expect_err("suite must turn red").to_string();
            assert!(failure.contains($expected), "wrong reason: {failure}");
        }
    };
}

red!(
    red_c1_recount,
    c1_idempotence,
    RecountsOnRerun,
    "second run committed units"
);
red!(
    red_c2_skip,
    c2_resumption,
    SkipsOnResume,
    "residue after purge"
);
red!(
    red_c3_neighbor,
    c3_scope_isolation,
    TouchesNeighbor,
    "neighbor state changed"
);
red!(
    red_c4_blind,
    c4_witness_honesty,
    BlindScanner,
    "scanner blind"
);
red!(
    red_c5_partial_ok,
    c5_fault_injection,
    PartialOkOnFault,
    "returned Ok"
);
red!(
    red_c6_progress,
    c6_cancel_safety,
    ProgressBeforeEffect,
    "residue after purge"
);
red!(
    red_c7_gate,
    c7_gate_respect,
    IgnoresGate,
    "visible after on_gate"
);
red!(
    red_c7_direct,
    c7_gate_respect,
    DirectRead,
    "around cx.reader"
);
red!(
    red_k1_gate,
    k1_gate_idempotent,
    NonIdempotentGate,
    "changed the state"
);
red!(
    red_k2_order,
    k2_determinism,
    NondeterministicOutput,
    "identical runs differ"
);

mod kernel {
    use contextra_ports::erasure::{EraseRequest, ErasureKernel, ResolvedScope};
    use contextra_ports::scanner::{ScanTechnique, WitnessLayer};
    use contextra_ports::{KeyPattern, KeyScope, Verdict};
    use contextra_testkit::erasure_mocks::*;
    use contextra_testkit::{mint_witness_for_tests, ManualClock};
    use contextra_types::*;

    #[tokio::test]
    async fn mock_kernel_contract_order_gate_lifetime_and_witnesses() {
        let layer = WitnessLayer::Custom("l".into());
        let kernel = MockErasureKernel::new(vec![layer.clone()]);
        kernel.insert_data(b"k/1".to_vec(), b"v".to_vec());
        kernel.insert_data(b"n/1".to_vec(), b"v".to_vec());
        let id = ErasureId::from_u128(9);
        let target = EraseTarget::Tenant {
            tenant: TenantId::try_new(1).unwrap(),
        };
        let keys = KeyScope::new(vec![(KeyPattern::Prefix(b"k/".to_vec()), Verdict::In)]).unwrap();
        let plan = ResolvedScope::new(id, target.kind(), &target, keys, Vec::new(), 0);
        let req = EraseRequest {
            id,
            target,
            reason: ErasureReason::UserRequest,
            policy: ErasurePolicy::default(),
        };
        assert!(!kernel.accept(&req, &plan).await.unwrap().existing);
        assert!(kernel.accept(&req, &plan).await.unwrap().existing);
        assert!(kernel.complete(id).await.is_err());
        assert!(kernel.seal(id, &[]).await.is_err());

        let gate = kernel.gate();
        assert!(!gate.check(b"k/1").is_blocked());
        let first = kernel.publish_gate(id).await.unwrap();
        assert_eq!(
            kernel.publish_gate(id).await.unwrap().gated_seq,
            first.gated_seq
        );
        assert!(gate.check(b"k/1").is_blocked() && !gate.check(b"n/1").is_blocked());

        let clock = ManualClock::new(1);
        let budget = ManualIoBudget::unlimited();
        let reader = kernel.privileged_reader(id).unwrap();
        assert!(reader.get(b"n/1").await.is_err());
        let progress = MockProgressSink::new();
        struct Never;
        impl contextra_ports::erasure::Cancel for Never {
            fn is_cancelled(&self) -> bool {
                false
            }
            fn cancelled(&self) -> contextra_ports::BoxFuture<'_, ()> {
                Box::pin(std::future::pending())
            }
        }
        let cx = contextra_ports::erasure::PurgeCx {
            erasure_id: id,
            clock: &clock,
            cancel: &Never,
            budget: &budget,
            cursor: None,
            reader: reader.as_ref(),
            progress: &progress,
            max_units: 8,
        };
        assert_eq!(
            kernel.purge_store(id, &cx).await.unwrap().units_committed,
            1
        );

        let dirty = mint_witness_for_tests(layer.clone(), 1, 1, ScanTechnique::Structural).unwrap();
        assert!(kernel.seal(id, &[dirty]).await.is_err());
        assert!(gate.check(b"k/1").is_blocked());
        let state = kernel
            .fail(id, Some(&layer), LayerErrorKind::Retryable)
            .await
            .unwrap();
        assert!(matches!(state, ErasureState::Failed { attempt: 1, .. }));
        assert!(
            gate.check(b"k/1").is_blocked(),
            "I-9: gate survives failure"
        );
        assert!(kernel.status(id).unwrap().reached.gated);
        kernel.purge_store(id, &cx).await.unwrap();

        let receipt = kernel.seal(id, &[]).await.unwrap();
        assert!(!receipt.guarantee.purged, "I-6: unmeasured is not purged");
        assert!(receipt
            .exceptions
            .contains(&ErasureException::NotMeasured { layer: "l".into() }));
        assert!(gate.check(b"k/1").is_blocked());
        kernel.complete(id).await.unwrap();
        assert!(!gate.check(b"k/1").is_blocked());
        assert!(kernel.open_jobs().is_empty());
    }
}

/// Rot-Proben der Unterprüfungen, die kein [`Defect`] erreicht (`R-12`).
mod unterpruefungen {
    use contextra_ports::erasure::{
        ErasureLayer, LayerError, PrivilegedRead, PurgeCx, PurgeOutcome, ResolvedScope,
    };
    use contextra_ports::gate::ReadGate;
    use contextra_ports::scanner::{LayerScanner, WitnessLayer};
    use contextra_ports::{BoxFuture, KeyPattern, KeyScope, Verdict};
    use contextra_testkit::conformance::erasure_layer::{self as suite, FaultSpec, LayerFixture};
    use contextra_testkit::conformance::ConformanceResult;
    use contextra_testkit::crash_vfs::{CrashSeed, CrashVfs};
    use contextra_testkit::erasure_mocks::{
        Defect, MockLayer, MockLayerFixture, MockPrivilegedRead,
    };
    use contextra_types::{Cursor, DocId, LayerErrorKind};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Arc;

    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Bruch {
        SeedFehlt,
        NieSichtbar,
        OhneWirkung,
        ReaderZuWeit,
        NachbarVerschwindet,
        ResteNichtPflanzbar,
        ScannerUnzerstoerbar,
        FalscheFehlerart,
        ZustandWandert,
        MaxUnitsIgnoriert,
        PurgeEndetNie,
        GateHaengt,
        GateDecktWiederAuf,
    }

    struct Layer {
        inner: MockLayer,
        bruch: Bruch,
        gate_calls: AtomicU64,
    }

    impl ErasureLayer for Layer {
        fn layer(&self) -> WitnessLayer {
            ErasureLayer::layer(&self.inner)
        }

        fn on_gate<'a>(&'a self, s: &'a ResolvedScope) -> BoxFuture<'a, Result<(), LayerError>> {
            let call = self.gate_calls.fetch_add(1, Ordering::SeqCst);
            if self.bruch == Bruch::GateHaengt && call > 0 {
                return Box::pin(std::future::poll_fn(|cx| {
                    cx.waker().wake_by_ref();
                    std::task::Poll::Pending
                }));
            }
            self.inner.on_gate(s)
        }

        fn purge<'a>(
            &'a self,
            s: &'a ResolvedScope,
            cx: &'a PurgeCx<'a>,
        ) -> BoxFuture<'a, Result<PurgeOutcome, LayerError>> {
            Box::pin(async move {
                let max_units = if self.bruch == Bruch::MaxUnitsIgnoriert {
                    usize::MAX
                } else {
                    cx.max_units
                };
                let inner_cx = PurgeCx {
                    erasure_id: cx.erasure_id,
                    clock: cx.clock,
                    cancel: cx.cancel,
                    budget: cx.budget,
                    cursor: cx.cursor.clone(),
                    reader: cx.reader,
                    progress: cx.progress,
                    max_units,
                };
                let mut out = self.inner.purge(s, &inner_cx).await?;
                if self.bruch == Bruch::PurgeEndetNie && out.progress.cursor.is_none() {
                    out.progress.cursor = Some(Cursor::new(b"999".to_vec()).expect("Cursor"));
                }
                Ok(out)
            })
        }

        fn scanner(&self) -> &dyn LayerScanner {
            self.inner.scanner()
        }
    }

    struct Fixture {
        inner: MockLayerFixture,
        layer: Layer,
        bruch: Bruch,
        layer_used: AtomicU64,
        digests: AtomicU64,
    }

    fn wrap(inner: MockLayerFixture, bruch: Bruch) -> Fixture {
        let layer = Layer {
            inner: inner.layer().clone(),
            bruch,
            gate_calls: AtomicU64::new(0),
        };
        Fixture {
            inner,
            layer,
            bruch,
            layer_used: AtomicU64::new(0),
            digests: AtomicU64::new(0),
        }
    }

    impl LayerFixture for Fixture {
        type Layer = Layer;

        fn new(vfs: CrashVfs) -> Self {
            wrap(MockLayerFixture::new(vfs), Bruch::OhneWirkung)
        }

        fn layer(&self) -> &Layer {
            self.layer_used.fetch_add(1, Ordering::SeqCst);
            &self.layer
        }

        fn seed(&self, n_scope: usize, n_neighbor: usize) {
            if self.bruch != Bruch::SeedFehlt {
                self.inner.seed(n_scope, n_neighbor);
            }
        }

        fn scope(&self) -> ResolvedScope {
            self.inner.scope()
        }

        fn neighbor_docs(&self) -> Vec<DocId> {
            if self.bruch == Bruch::SeedFehlt {
                return Vec::new();
            }
            self.inner.neighbor_docs()
        }

        fn neighbor_digest(&self) -> [u8; 32] {
            self.inner.neighbor_digest()
        }

        fn state_digest(&self) -> [u8; 32] {
            match self.bruch {
                Bruch::OhneWirkung => [0; 32],
                Bruch::ZustandWandert => {
                    let mut digest = self.inner.state_digest();
                    digest[0] ^= self.digests.fetch_add(1, Ordering::SeqCst).to_le_bytes()[0];
                    digest
                }
                _ => self.inner.state_digest(),
            }
        }

        fn plant_residue(&self) {
            if self.bruch != Bruch::ResteNichtPflanzbar {
                self.inner.plant_residue();
            }
        }

        fn inject_fault(&self, f: FaultSpec) {
            match (self.bruch, f) {
                (Bruch::ScannerUnzerstoerbar, FaultSpec::BrokenScanner) => {}
                (Bruch::FalscheFehlerart, FaultSpec::Io) => {
                    self.inner.inject_fault(FaultSpec::Corrupt);
                }
                _ => self.inner.inject_fault(f),
            }
        }

        fn reader(&self) -> Arc<dyn PrivilegedRead> {
            if self.bruch != Bruch::ReaderZuWeit {
                return self.inner.reader();
            }
            let all = KeyScope::new(vec![
                (KeyPattern::Prefix(b"doc/".to_vec()), Verdict::In),
                (KeyPattern::Prefix(b"other/".to_vec()), Verdict::In),
            ])
            .expect("Präfixmuster");
            Arc::new(MockPrivilegedRead::new(all))
        }

        fn foreign_key(&self) -> Vec<u8> {
            self.inner.foreign_key()
        }

        fn gate(&self) -> Arc<dyn ReadGate> {
            self.inner.gate()
        }

        fn is_visible(&self, doc: DocId) -> bool {
            let scoped = doc.0 % 2 == 0;
            match self.bruch {
                Bruch::NieSichtbar => false,
                Bruch::NachbarVerschwindet if !scoped => {
                    self.layer_used.load(Ordering::SeqCst) == 0
                }
                Bruch::GateDecktWiederAuf
                    if scoped && self.layer.gate_calls.load(Ordering::SeqCst) > 1 =>
                {
                    true
                }
                _ => self.inner.is_visible(doc),
            }
        }

        fn direct_blocked_reads(&self) -> u64 {
            self.inner.direct_blocked_reads()
        }
    }

    fn assert_red(result: ConformanceResult, bruch: Bruch, expected: &str) {
        let failure = result.expect_err("suite must turn red").to_string();
        assert!(failure.contains(expected), "{bruch:?}: {failure}");
    }

    macro_rules! rot {
        ($case:ident, $bruch:ident, $expected:literal) => {
            assert_red(
                suite::$case(|vfs| wrap(MockLayerFixture::new(vfs), Bruch::$bruch)).await,
                Bruch::$bruch,
                $expected,
            );
        };
    }

    #[tokio::test]
    async fn jede_unterpruefung_wird_rot() {
        rot!(c1_idempotence, SeedFehlt, "did not create");
        rot!(c1_idempotence, NieSichtbar, "must be visible");
        rot!(c1_idempotence, PurgeEndetNie, "does not terminate");
        rot!(
            c1_idempotence,
            ZustandWandert,
            "second run changed the state"
        );
        rot!(c2_resumption, OhneWirkung, "no observable effect");
        rot!(c2_resumption, MaxUnitsIgnoriert, "no intermediate cursor");
        rot!(c3_scope_isolation, ReaderZuWeit, "outside the scope");
        rot!(
            c3_scope_isolation,
            NachbarVerschwindet,
            "neighbor no longer visible"
        );
        rot!(
            c4_witness_honesty,
            ResteNichtPflanzbar,
            "planted residue not reported"
        );
        rot!(c4_witness_honesty, ScannerUnzerstoerbar, "broken scanner");
        rot!(c5_fault_injection, FalscheFehlerart, "expected Retryable");
        rot!(
            c7_gate_respect,
            NachbarVerschwindet,
            "neighbor hidden by on_gate"
        );
        rot!(k1_gate_idempotent, GateHaengt, "poll budget");
        rot!(k1_gate_idempotent, GateDecktWiederAuf, "re-exposed");
    }

    /// Nach einem Absturz ist „existiert die Datei?“ unbeantwortet, nicht „schon gelöscht“.
    #[tokio::test]
    async fn referenzschicht_meldet_nach_absturz_keinen_erfolg() {
        use contextra_testkit::erasure_mocks::{ManualIoBudget, MockProgressSink};
        struct Never;
        impl contextra_ports::erasure::Cancel for Never {
            fn is_cancelled(&self) -> bool {
                false
            }
            fn cancelled(&self) -> BoxFuture<'_, ()> {
                Box::pin(std::future::pending())
            }
        }
        let vfs = CrashVfs::new(CrashSeed(3));
        let fixture = MockLayerFixture::with_defect(vfs.clone(), Defect::None);
        fixture.seed(3, 1);
        let scope = fixture.scope();
        let reader = fixture.reader();
        let clock = contextra_testkit::ManualClock::new(1);
        let budget = ManualIoBudget::unlimited();
        let progress = MockProgressSink::new();
        vfs.crash_after(vfs.op_count());
        let cx = PurgeCx {
            erasure_id: contextra_types::ErasureId::from_u128(1),
            clock: &clock,
            cancel: &Never,
            budget: &budget,
            cursor: None,
            reader: reader.as_ref(),
            progress: &progress,
            max_units: 8,
        };
        let error = fixture.layer().purge(&scope, &cx).await.unwrap_err();
        assert_eq!(error.kind, LayerErrorKind::Retryable);
    }
}
