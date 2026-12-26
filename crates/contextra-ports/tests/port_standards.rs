//! Standardmethoden, Weiterleitungen und `Debug`-Redaktion der Ports (`B-155` bis `B-159`).

#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use std::collections::BTreeMap;
use std::io;
use std::ops::Bound;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use bytes::Bytes;
use contextra_ports::policy::EgressDecision;
use contextra_ports::scanner::{MeasureKind, ScanSession};
use contextra_ports::{
    BoxFuture, CatalogColId, CollectionName, CommitRequest, CommitSeq, ContextSegment,
    GenerationId, GroundingAssessment, InMemoryMetricsSink, KvPair, LayerError, LayerScanner,
    MetricKey, MetricsSink, RequestContext, ResolvedScope, Result, ScanMethod, ScanTechnique,
    StorageEngine, StorageStats, SystemClock, TenantId, TxId, VerifiedVia, Vfs, VfsFile,
    VfsOpenOptions, WitnessLayer,
};
use contextra_types::{DocKey, ErasureError, ErasureId, LayerErrorKind, TargetKind};
use futures_util::FutureExt;

// ── `Debug` (B-155, B-156) ──

#[test]
fn debug_von_commit_request_enthaelt_weder_nutzdaten_noch_namen() {
    let geheim = || Bytes::from_static(b"GEHEIM");
    let name = || CollectionName::try_new("geheimsammlung").unwrap();
    let tenant = TenantId::SYSTEM;
    let col = CatalogColId(1);
    let anfragen = [
        CommitRequest::SubmitBatch { ops: Vec::new() },
        CommitRequest::CreateCollection {
            tenant,
            name: name(),
            expected_dim: Some(3),
            fingerprint_bytes: Some(b"GEHEIM".to_vec()),
        },
        CommitRequest::BindFingerprint {
            tenant,
            col,
            dim: 3,
            fingerprint_bytes: geheim(),
        },
        CommitRequest::CompactCutover {
            tenant,
            col,
            new_gen: GenerationId(1),
            new_next_slot: 0,
            rewritten_manifests: vec![(
                DocKey::try_new(b"GEHEIM".to_vec()).unwrap(),
                None,
                geheim(),
            )],
            expected_mutation: CommitSeq::from_wire(1),
        },
        CommitRequest::DropCollection {
            tenant,
            name: name(),
            intent_key: geheim(),
            intent_value: geheim(),
        },
    ];
    let ausgabe = format!("{anfragen:?}");
    assert!(!ausgabe.to_lowercase().contains("geheim"), "{ausgabe}");
    assert!(!ausgabe.contains("71, 69, 72"), "{ausgabe}");
    assert!(ausgabe.contains("intent_value_len: 6"), "{ausgabe}");
}

#[test]
fn debug_von_inhaltstypen_zeigt_nur_laengen() {
    let segment = ContextSegment::new(7, "GEHEIM");
    let egress = [
        EgressDecision::Allow,
        EgressDecision::Redact("GEHEIM".into()),
        EgressDecision::Deny("regel-4".into()),
    ];
    let grounding = GroundingAssessment {
        score: 0.5,
        is_grounded: false,
        reason: Some("GEHEIM".into()),
    };
    let ausgabe = format!("{segment:?} {egress:?} {grounding:?}");
    assert!(!ausgabe.contains("GEHEIM"), "{ausgabe}");
    assert!(ausgabe.contains("text_len: 6"), "{ausgabe}");
    assert!(ausgabe.contains("Redact(len=6)"), "{ausgabe}");
    assert!(ausgabe.contains("regel-4"), "{ausgabe}");
    assert!(ausgabe.contains("reason_len: Some(6)"), "{ausgabe}");
}

// ── `VfsFile`-Standardmethoden (B-157) ──

/// Liefert je Aufruf höchstens zwei Bytes und meldet beim ersten Mal `Interrupted`.
struct Haeppchen {
    daten: Mutex<Vec<u8>>,
    unterbrochen: Mutex<bool>,
    fehler_ab: Option<u64>,
}

impl Haeppchen {
    fn neu(daten: &[u8]) -> Self {
        Self {
            daten: Mutex::new(daten.to_vec()),
            unterbrochen: Mutex::new(false),
            fehler_ab: None,
        }
    }
}

impl VfsFile for Haeppchen {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> io::Result<usize> {
        let mut unterbrochen = self.unterbrochen.lock().unwrap();
        if !*unterbrochen {
            *unterbrochen = true;
            return Err(io::ErrorKind::Interrupted.into());
        }
        if self.fehler_ab.is_some_and(|ab| offset >= ab) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let daten = self.daten.lock().unwrap();
        let von = usize::try_from(offset).unwrap().min(daten.len());
        let n = buf.len().min(2).min(daten.len() - von);
        buf[..n].copy_from_slice(&daten[von..von + n]);
        Ok(n)
    }
    fn write_at(&self, buf: &[u8], offset: u64) -> io::Result<usize> {
        let mut daten = self.daten.lock().unwrap();
        let von = usize::try_from(offset).unwrap();
        let bis = von + buf.len();
        if daten.len() < bis {
            daten.resize(bis, 0);
        }
        daten[von..bis].copy_from_slice(buf);
        Ok(buf.len())
    }
    fn set_len(&self, len: u64) -> io::Result<()> {
        self.daten
            .lock()
            .unwrap()
            .resize(usize::try_from(len).unwrap(), 0);
        Ok(())
    }
    fn len(&self) -> io::Result<u64> {
        Ok(self.daten.lock().unwrap().len() as u64)
    }
    fn sync_data(&self) -> io::Result<()> {
        Ok(())
    }
    fn sync_all(&self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn read_verified_liest_ueber_teil_reads_hinweg_bis_len_oder_dateiende() {
    let datei = Haeppchen::neu(b"abcdefg");
    let (bytes, via) = datei.read_verified(1, 5).unwrap();
    assert_eq!(bytes, b"bcdef");
    assert_eq!(via, VerifiedVia::Cached);
    // Eine riesige Länge aus beschädigten Daten wird nicht vorab belegt.
    assert_eq!(datei.read_verified(0, usize::MAX).unwrap().0, b"abcdefg");
    assert!(datei.read_verified(100, 4).unwrap().0.is_empty());
    assert!(datei.read_verified(0, 0).unwrap().0.is_empty());
}

#[test]
fn read_verified_reicht_fehler_durch() {
    let mut datei = Haeppchen::neu(b"abcdefg");
    datei.fehler_ab = Some(2);
    let fehler = datei.read_verified(0, 7).unwrap_err();
    assert_eq!(fehler.kind(), io::ErrorKind::PermissionDenied);
}

#[test]
fn vfs_file_standardmethoden() {
    let datei = Haeppchen::neu(b"ab");
    assert_eq!(datei.append(b"cd").unwrap(), 2);
    assert_eq!(datei.len().unwrap(), 4);
    assert!(!datei.is_empty().unwrap());
    datei.set_len(0).unwrap();
    assert!(datei.is_empty().unwrap());
    assert_eq!(datei.write_at_dontcache(b"x", 0).unwrap(), 1);
    datei.advise_dontneed(0, 1).unwrap();
    assert_eq!(
        datei.preallocate(0, 8).unwrap_err().kind(),
        io::ErrorKind::Unsupported
    );
}

// ── `Vfs`: Standardmethoden und Weiterleitung über `Arc` ──

/// Nur die Pflichtmethoden.
struct Minimal;

impl Vfs for Minimal {
    fn read(&self, _: &Path) -> Result<Vec<u8>> {
        Ok(vec![1])
    }
    fn write_atomic(&self, _: &Path, _: &[u8]) -> Result<()> {
        Ok(())
    }
    fn create_dir_all(&self, _: &Path) -> Result<()> {
        Ok(())
    }
    fn remove_file(&self, _: &Path) -> Result<()> {
        Ok(())
    }
    fn exists(&self, _: &Path) -> Result<bool> {
        Ok(true)
    }
    fn len(&self, _: &Path) -> Result<u64> {
        Ok(1)
    }
    fn list_dir(&self, _: &Path) -> Result<Vec<String>> {
        Ok(vec!["a".into()])
    }
    fn sync_dir(&self, _: &Path) -> Result<()> {
        Ok(())
    }
}

#[test]
fn vfs_standardmethoden_verweigern_statt_zu_raten() {
    let p = Path::new("x");
    let vfs = Minimal;
    let opts = VfsOpenOptions::write_create();
    assert!(opts.write && opts.create && !opts.read);
    assert!(vfs.open(p, &opts).is_err());
    assert!(vfs.open_direct(p).is_err());
    assert!(vfs.read_at(p, 0, &mut [0u8; 1]).is_err());
    assert!(vfs.read_verified(p, 0, 1).is_err());
    assert!(vfs.rename(p, p).is_err());
    assert!(vfs.write_atomic_private(p, b"k").is_err());
    assert_eq!(vfs.link_count(p).unwrap(), None);
    assert!(vfs.open_sealed_source(p).unwrap().is_none());
    vfs.set_readonly(p).unwrap();
    assert_eq!(vfs.read_dir(p).unwrap(), vec![PathBuf::from("x/a")]);
    assert_eq!(vfs.list(p).unwrap(), vec!["a".to_string()]);
    vfs.unlink(p).unwrap();
}

/// Überschreibt jede Methode und merkt sich den Aufruf.
#[derive(Default)]
struct Protokoll(Mutex<Vec<&'static str>>);

impl Protokoll {
    fn merke<T>(&self, name: &'static str, wert: T) -> Result<T> {
        self.0.lock().unwrap().push(name);
        Ok(wert)
    }
}

impl Vfs for Protokoll {
    fn open(&self, _: &Path, _: &VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
        self.merke("open", Box::new(Haeppchen::neu(b"")) as Box<dyn VfsFile>)
    }
    fn open_direct(&self, _: &Path) -> Result<Box<dyn VfsFile>> {
        self.merke(
            "open_direct",
            Box::new(Haeppchen::neu(b"")) as Box<dyn VfsFile>,
        )
    }
    fn advise_dontneed(&self, _: &dyn VfsFile, _: u64, _: u64) {
        self.0.lock().unwrap().push("advise_dontneed");
    }
    fn advise_random(&self, _: &dyn VfsFile) {
        self.0.lock().unwrap().push("advise_random");
    }
    fn fs_class(&self, _: &Path) -> Result<contextra_ports::FsClass> {
        self.merke("fs_class", contextra_ports::FsClass::Unknown)
    }
    fn read_at(&self, _: &Path, _: u64, _: &mut [u8]) -> Result<usize> {
        self.merke("read_at", 0)
    }
    fn read_verified(&self, _: &Path, _: u64, _: usize) -> Result<(Vec<u8>, VerifiedVia)> {
        self.merke("read_verified", (Vec::new(), VerifiedVia::Direct))
    }
    fn read(&self, _: &Path) -> Result<Vec<u8>> {
        self.merke("read", Vec::new())
    }
    fn write_atomic(&self, _: &Path, _: &[u8]) -> Result<()> {
        self.merke("write_atomic", ())
    }
    fn write_atomic_private(&self, _: &Path, _: &[u8]) -> Result<()> {
        self.merke("write_atomic_private", ())
    }
    fn create_dir_all(&self, _: &Path) -> Result<()> {
        self.merke("create_dir_all", ())
    }
    fn remove_file(&self, _: &Path) -> Result<()> {
        self.merke("remove_file", ())
    }
    fn unlink(&self, _: &Path) -> Result<()> {
        self.merke("unlink", ())
    }
    fn rename(&self, _: &Path, _: &Path) -> Result<()> {
        self.merke("rename", ())
    }
    fn read_dir(&self, _: &Path) -> Result<Vec<PathBuf>> {
        self.merke("read_dir", Vec::new())
    }
    fn exists(&self, _: &Path) -> Result<bool> {
        self.merke("exists", false)
    }
    fn len(&self, _: &Path) -> Result<u64> {
        self.merke("len", 0)
    }
    fn link_count(&self, _: &Path) -> Result<Option<u64>> {
        self.merke("link_count", None)
    }
    fn set_readonly(&self, _: &Path) -> Result<()> {
        self.merke("set_readonly", ())
    }
    fn list_dir(&self, _: &Path) -> Result<Vec<String>> {
        self.merke("list_dir", Vec::new())
    }
    fn list(&self, _: &Path) -> Result<Vec<String>> {
        self.merke("list", Vec::new())
    }
    fn sync_dir(&self, _: &Path) -> Result<()> {
        self.merke("sync_dir", ())
    }
    fn open_sealed_source(&self, _: &Path) -> Result<Option<std::fs::File>> {
        self.merke("open_sealed_source", None)
    }
}

/// Erzwingt den Aufruf über den `Arc`-Blanket statt über `Deref` auf `T`.
fn rufe_alle<V: Vfs>(vfs: &V) -> Result<()> {
    let p = Path::new("x");
    let datei = vfs.open(p, &VfsOpenOptions::read_only())?;
    vfs.open_direct(p)?;
    vfs.advise_dontneed(datei.as_ref(), 0, 1);
    vfs.advise_random(datei.as_ref());
    vfs.fs_class(p)?;
    vfs.read_at(p, 0, &mut [])?;
    vfs.read_verified(p, 0, 0)?;
    vfs.read(p)?;
    vfs.write_atomic(p, b"")?;
    vfs.write_atomic_private(p, b"")?;
    vfs.create_dir_all(p)?;
    vfs.remove_file(p)?;
    vfs.unlink(p)?;
    vfs.rename(p, p)?;
    vfs.read_dir(p)?;
    vfs.exists(p)?;
    vfs.len(p)?;
    vfs.link_count(p)?;
    vfs.set_readonly(p)?;
    vfs.list_dir(p)?;
    vfs.list(p)?;
    vfs.sync_dir(p)?;
    vfs.open_sealed_source(p)?;
    Ok(())
}

#[test]
fn arc_vfs_leitet_jede_methode_weiter() {
    let vfs = Arc::new(Protokoll::default());
    rufe_alle(&vfs).unwrap();
    let erwartet = [
        "open",
        "open_direct",
        "advise_dontneed",
        "advise_random",
        "fs_class",
        "read_at",
        "read_verified",
        "read",
        "write_atomic",
        "write_atomic_private",
        "create_dir_all",
        "remove_file",
        "unlink",
        "rename",
        "read_dir",
        "exists",
        "len",
        "link_count",
        "set_readonly",
        "list_dir",
        "list",
        "sync_dir",
        "open_sealed_source",
    ];
    assert_eq!(*vfs.0.lock().unwrap(), erwartet);
}

// ── `StorageEngine`-Standardmethoden (B-158) ──

#[derive(Default)]
struct Karte(Mutex<BTreeMap<Vec<u8>, Bytes>>);

impl StorageEngine for Karte {
    fn get<'a>(&'a self, key: &'a [u8]) -> BoxFuture<'a, Result<Option<Bytes>>> {
        Box::pin(async move { Ok(self.0.lock().unwrap().get(key).cloned()) })
    }
    fn get_at_seq<'a>(&'a self, key: &'a [u8], _: u64) -> BoxFuture<'a, Result<Option<Bytes>>> {
        self.get(key)
    }
    fn put<'a>(&'a self, _: TxId, key: &'a [u8], value: &'a [u8]) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            self.0
                .lock()
                .unwrap()
                .insert(key.to_vec(), Bytes::copy_from_slice(value));
            Ok(())
        })
    }
    fn delete<'a>(&'a self, _: TxId, key: &'a [u8]) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            self.0.lock().unwrap().remove(key);
            Ok(())
        })
    }
    fn commit<'a>(&'a self, _: TxId) -> BoxFuture<'a, Result<()>> {
        Box::pin(async { Ok(()) })
    }
    fn rollback<'a>(&'a self, _: TxId) -> BoxFuture<'a, Result<()>> {
        Box::pin(async { Ok(()) })
    }
    fn rollback_to_tx<'a>(&'a self, _: TxId) -> BoxFuture<'a, Result<()>> {
        Box::pin(async { Ok(()) })
    }
    fn flush<'a>(&'a self) -> BoxFuture<'a, Result<()>> {
        Box::pin(async { Ok(()) })
    }
    fn stats<'a>(&'a self) -> BoxFuture<'a, Result<StorageStats>> {
        Box::pin(async {
            Ok(StorageStats {
                num_segments: 0,
                total_size_bytes: 0,
                memtable_size_bytes: 0,
            })
        })
    }
    fn last_seq_no<'a>(&'a self) -> BoxFuture<'a, Result<u64>> {
        Box::pin(async { Ok(0) })
    }
    fn last_tx_id<'a>(&'a self) -> BoxFuture<'a, Result<TxId>> {
        Box::pin(async { Ok(TxId(0)) })
    }
    fn pin_checkpoint<'a>(&'a self, _: u64) -> BoxFuture<'a, Result<()>> {
        Box::pin(async { Ok(()) })
    }
    fn unpin_checkpoint<'a>(&'a self, _: u64) -> BoxFuture<'a, Result<()>> {
        Box::pin(async { Ok(()) })
    }
    fn scan_prefix<'a>(&'a self, prefix: &'a [u8]) -> BoxFuture<'a, Result<Vec<KvPair>>> {
        Box::pin(async move {
            Ok(self
                .0
                .lock()
                .unwrap()
                .iter()
                .filter(|(k, _)| k.starts_with(prefix))
                .map(|(k, v)| (Bytes::copy_from_slice(k), v.clone()))
                .collect())
        })
    }
    fn scan<'a>(
        &'a self,
        _: Bound<&'a [u8]>,
        _: Bound<&'a [u8]>,
        _: Option<usize>,
    ) -> BoxFuture<'a, Result<Vec<KvPair>>> {
        Box::pin(async { Ok(Vec::new()) })
    }
}

fn fertig<T>(zukunft: BoxFuture<'_, T>) -> T {
    zukunft.now_or_never().unwrap()
}

fn gefuellt() -> Karte {
    let karte = Karte::default();
    let paare: Vec<KvPair> = ["p:1", "p:2", "p:3", "q:1"]
        .iter()
        .map(|k| (Bytes::from_static(k.as_bytes()), Bytes::from_static(b"v")))
        .collect();
    fertig(karte.put_batch(TxId(1), &paare)).unwrap();
    karte
}

#[test]
fn scan_prefix_bounded_standard_blaettert_und_liefert_bei_limit_null_nichts() {
    let karte = gefuellt();
    let (leer, weiter) = fertig(karte.scan_prefix_bounded(b"p:", 0, None)).unwrap();
    assert!(leer.is_empty() && weiter.is_none());

    let (seite, weiter) = fertig(karte.scan_prefix_bounded(b"p:", 2, None)).unwrap();
    assert_eq!(seite.len(), 2);
    assert_eq!(weiter.as_deref(), Some(b"p:2".as_slice()));
    let (rest, weiter) = fertig(karte.scan_prefix_bounded(b"p:", 2, Some(b"p:2"))).unwrap();
    assert_eq!(rest.len(), 1);
    assert!(weiter.is_none());
}

#[test]
fn storage_engine_standardmethoden() {
    let karte = gefuellt();
    let tx = TxId(1);
    let schluessel: [&[u8]; 2] = [b"p:1", b"fehlt"];
    let werte = fertig(karte.multi_get_at(&schluessel, 0)).unwrap();
    assert_eq!(werte, vec![Some(Bytes::from_static(b"v")), None]);
    assert!(fertig(karte.get_tracked(tx, b"p:1")).unwrap().is_some());
    assert!(fertig(karte.get_at_seq_tracked(tx, b"p:1", 0))
        .unwrap()
        .is_some());
    assert_eq!(
        fertig(karte.scan_prefix_tracked(tx, b"p:")).unwrap().len(),
        3
    );
    assert!(!karte.supports_ssi_tracking());
    // Ohne atomare Umsetzung wird verweigert, nicht nachgebildet.
    assert!(fertig(karte.put_if_absent(tx, b"n", b"v")).is_err());
    assert!(fertig(karte.scan_prefix_at(b"p:", 0)).is_err());
    assert!(fertig(karte.scan_bounded(Bound::Unbounded, Bound::Unbounded, 1, None)).is_err());
    assert_eq!(fertig(karte.delete_prefix(tx, b"p:")).unwrap(), 3);
    assert_eq!(fertig(karte.scan_prefix(b"")).unwrap().len(), 1);
}

// ── Metriken (B-159) ──

#[test]
fn histogramm_ordnet_grenzwerte_ein_und_haelt_nicht_endliche_werte_fern() {
    let sink = Arc::new(InMemoryMetricsSink::new());
    let werte = [
        0.001,
        0.005,
        0.010,
        0.050,
        0.100,
        0.500,
        1.0,
        5.0,
        10.0,
        10.5,
        f64::NAN,
        f64::INFINITY,
    ];
    for wert in werte {
        MetricsSink::record_histogram(&sink, "h", wert, &[]);
    }
    MetricsSink::record_counter(&sink, "c", 2, &[("b", "2"), ("a", "1")]);
    MetricsSink::record_counter(&sink, "c", 1, &[("a", "1"), ("b", "2")]);
    MetricsSink::record_gauge(&sink, "g", 1.5, &[]);

    let snap = sink.snapshot();
    let h = &snap.histograms[&MetricKey::new("h", &[])];
    assert_eq!(h.count, 10);
    assert!(h.sum.is_finite());
    assert_eq!((h.min, h.max), (Some(0.001), Some(10.5)));
    assert_eq!(h.buckets["non_finite"], 2);
    assert_eq!(h.buckets.len(), 11);
    assert!(h
        .buckets
        .iter()
        .filter(|(name, _)| name.as_str() != "non_finite")
        .all(|(_, n)| *n == 1));
    assert_eq!(
        snap.counters[&MetricKey::new("c", &[("a", "1"), ("b", "2")])],
        3
    );
    assert_eq!(snap.gauges[&MetricKey::new("g", &[])], 1.5);
}

// ── Scanner und Fehlerumwandlung ──

struct Leer(ScanTechnique);

impl LayerScanner for Leer {
    fn layer(&self) -> WitnessLayer {
        WitnessLayer::WalAllSegments
    }
    fn scan_units(
        &self,
        session: &mut ScanSession,
        _: &RequestContext,
        _: &ResolvedScope,
    ) -> Result<()> {
        if !matches!(
            self.0,
            ScanTechnique::NotMeasured(_) | ScanTechnique::FeatureDisabled
        ) {
            session.record_control_match();
            session.record_unit([9; 32], true);
        }
        Ok(())
    }
}

#[test]
fn witness_leitet_messart_und_methode_aus_der_technik_ab() {
    let tenant = TenantId::try_new(1).unwrap();
    let scope = ResolvedScope::new(
        ErasureId::new([1; 16]),
        TargetKind::Tenant,
        &contextra_types::EraseTarget::Tenant { tenant },
        Default::default(),
        Vec::new(),
        0,
    )
    .with_expected_layers(vec![WitnessLayer::WalAllSegments]);
    assert_eq!(scope.expected_layers.len(), 1);

    let ctx = RequestContext::new(tenant, TxId(1));
    let uhr = SystemClock::new();
    let messe = |technik: ScanTechnique| {
        Leer(technik.clone())
            .scan(&ctx, &scope, technik, &uhr)
            .unwrap()
    };
    for technik in [
        ScanTechnique::Structural,
        ScanTechnique::DecryptedView,
        ScanTechnique::IndexIntrospection,
    ] {
        let w = messe(technik);
        assert_eq!(w.measure_kind(), MeasureKind::Complete);
        assert_eq!(w.method(), &ScanMethod::Structural);
        assert_eq!(w.remaining(), 1);
        assert!(w.measured_at() > 0);
    }
    assert_eq!(
        messe(ScanTechnique::NeedleScan).measure_kind(),
        MeasureKind::Sample { n: 1, total: 1 }
    );
    let ungemessen = messe(ScanTechnique::NotMeasured("kein Zugriff".into()));
    assert_eq!(ungemessen.measure_kind(), MeasureKind::NotMeasured);
    assert_eq!(
        ungemessen.method(),
        &ScanMethod::NotMeasured("kein Zugriff".into())
    );
    let aus = messe(ScanTechnique::FeatureDisabled);
    assert_eq!(aus.method(), &ScanMethod::FeatureDisabled);
    assert_eq!(aus.technique(), &ScanTechnique::FeatureDisabled);
}

#[test]
fn witness_layer_namen_sind_umkehrbar_und_layer_fehler_behaelt_die_schicht() {
    for name in [
        "LsmMemtable",
        "SsTableAllLevels",
        "HnswIndex",
        "WalAllSegments",
        "CsrGraph",
        "EmbeddingCache",
        "TextSegments",
        "VectorSegments",
        "Checkpoints",
        "Quarantine",
        "Eigene",
    ] {
        assert_eq!(WitnessLayer::from(name.to_string()).as_str(), name);
    }
    let fehler = ErasureError::from(LayerError {
        kind: LayerErrorKind::ScopeViolation,
        layer: WitnessLayer::CsrGraph,
        detail: "test",
    });
    assert!(matches!(
        fehler,
        ErasureError::Layer { ref layer, kind: LayerErrorKind::ScopeViolation } if layer == "CsrGraph"
    ));
}
