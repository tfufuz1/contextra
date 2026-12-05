#![cfg(feature = "types-compat")]
//! Allocation Profiling Harness for contextra-text
//! Measures heap allocation count, bytes allocated, execution time, and throughput
//! for 10,000 documents (~500 words per document) across German and English workloads.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// Profiling-Harness: misst reale Wanduhrzeit ausschließlich für die Ausgabe (keine Assertion darauf).
#![allow(clippy::disallowed_methods)]

use contextra_ports::TextIndex;
use contextra_text::inverted::{InvertedIndex, Language};
use contextra_text::tokenizer::{DefaultTokenizer, GermanMorphTokenizer, Tokenizer};
use contextra_types::{DocId, TxId};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::Arc;
use std::time::Instant;
use unicode_segmentation::UnicodeSegmentation;

struct CountingAllocator;

// Zähler je Thread: Der Allokator gilt für das gesamte Integrations-Binary, parallel laufende
// Tests dürfen die Budgets nicht verfälschen. `#[tokio::test]` nutzt eine Current-Thread-Runtime,
// die gemessene Arbeit läuft also vollständig auf dem Test-Thread. `const`-Initialisierung ohne
// Destruktor: der Zugriff aus dem Allokator allokiert selbst nicht.
thread_local! {
    static ALLOC_COUNT: Cell<u64> = const { Cell::new(0) };
    static DEALLOC_COUNT: Cell<u64> = const { Cell::new(0) };
    static ALLOC_BYTES: Cell<u64> = const { Cell::new(0) };
}

fn add(counter: &'static std::thread::LocalKey<Cell<u64>>, n: u64) {
    // `try_with`: Allokationen während des Thread-Abbaus werden nicht gezählt.
    let _ = counter.try_with(|c| c.set(c.get().wrapping_add(n)));
}

// SAFETY: `CountingAllocator` implements `GlobalAlloc` by delegating directly to `std::alloc::System`.
// Invariants & Safety Proof:
// 1. Thread Safety: Counters are thread-local `Cell`s; no state is shared between threads.
// 2. Memory Safety: All heap allocations and deallocations are forwarded unchanged to `std::alloc::System`.
// 3. Trait Contract: `alloc` and `dealloc` obey all layout and pointer invariants required by the `GlobalAlloc` contract.
#[allow(unsafe_code)]
// SAFETY: GlobalAlloc forwarder implementation (siehe Invarianten oben).
unsafe impl GlobalAlloc for CountingAllocator {
    // SAFETY: Thread-safe delegation to System allocator.
    // SAFETY: Layout invariants (size, alignment) are guaranteed by the `GlobalAlloc` contract caller.
    #[allow(unsafe_code)]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: Layout verified by GlobalAlloc caller.
        add(&ALLOC_COUNT, 1);
        add(&ALLOC_BYTES, layout.size() as u64);
        // SAFETY: `layout` is guaranteed valid by caller of `GlobalAlloc::alloc`, forwarded directly to `System.alloc`.
        #[allow(unsafe_code)]
        let ptr = unsafe { System.alloc(layout) }; // SAFETY: Forward layout to System allocator.
        ptr
    }

    // SAFETY: Pointer and layout invariants are guaranteed by the `GlobalAlloc` contract caller (`ptr` was allocated by `alloc` with matching `layout`).
    #[allow(unsafe_code)]
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: Pointer and layout verified by GlobalAlloc caller.
        add(&DEALLOC_COUNT, 1);
        // SAFETY: `ptr` and `layout` are guaranteed valid by caller of `GlobalAlloc::dealloc`, forwarded directly to `System.dealloc`.
        #[allow(unsafe_code)]
        unsafe {
            System.dealloc(ptr, layout)
        }; // SAFETY: Forward ptr and layout to System allocator.
    }
}

#[global_allocator]
static A: CountingAllocator = CountingAllocator;

fn reset_stats() {
    ALLOC_COUNT.set(0);
    DEALLOC_COUNT.set(0);
    ALLOC_BYTES.set(0);
}

fn get_stats() -> (u64, u64, u64) {
    (ALLOC_COUNT.get(), DEALLOC_COUNT.get(), ALLOC_BYTES.get())
}

#[path = "support/fast_ram_storage.rs"]
pub(crate) mod fast_ram_storage;
use fast_ram_storage::FastRamStorage;

/// Generates a realistic German text document with ~500 words.
fn generate_german_doc(doc_idx: usize) -> String {
    let sentence_templates = [
        "Das Bundesverfassungsgericht entschied über die Datenschutzrichtlinie und die Sicherheitsarchitektur der Informationstechnik im Mittelstand.",
        "Der Arbeitsvertrag regelt das Gehalt, die Urlaubsansprüche und die Arbeitszeit für die Mitarbeiter im Unternehmen.",
        "Im Qualitätsmanagementsystem sind alle Prozesse zur Auftragsbestätigung, Rechnungsstellung und Qualitätsprüfung genau dokumentiert.",
        "Die Gesellschafsführung plant die Umstellung auf cloudbasierte Vektorsuche und hybrides Suchmaschinen-Indexing.",
        "Ein Urlaubsantragsprozess erfordert die Abstimmung zwischen Abteilungsleiter, Personalabteilung und Betriebsrat.",
        "Für die Softwareentwicklung werden moderne Programmiersprachen wie Rust für hohe Performance und Speichersicherheit verwendet.",
        "Die Lagerbestandsverwaltung optimiert die Lieferkette, reduziert die Verwaltungskosten und verbessert das Zahlungsziel.",
        "Im Beratungsgespräch wurden Fragen zur Haftungsbeschränkung, Risikobewertung und Vertragsgestaltung ausführlich erörtert.",
        "Die Sicherheitsüberprüfung der IT-Infrastruktur verhinderte potenzielle Datenlecks und stärkte das Vertrauen der Geschäftspartner.",
        "Durch die kontinuierliche Wartungsarbeit wird der unterbrechungsfreie Betrieb der Produktionsanlagen sichergestellt.",
    ];

    let mut doc = String::with_capacity(3500);
    doc.push_str(&format!("Dokument ID {} - ", doc_idx));
    for i in 0..35 {
        let template = *sentence_templates
            .get((doc_idx + i) % sentence_templates.len())
            .expect("index in range");
        doc.push_str(template);
        doc.push(' ');
    }
    doc
}

/// Generates a realistic English text document with ~500 words.
fn generate_english_doc(doc_idx: usize) -> String {
    let sentence_templates = [
        "The Supreme Court issued a landmark ruling regarding data privacy regulations and enterprise information security standards.",
        "The employment contract specifies salary compensation, paid time off policies, and working hours for technical staff.",
        "Under the quality management system, procedures for order confirmation, invoicing, and quality assurance are rigorously defined.",
        "Executive management plans the transition to cloud-native vector search and hybrid search engine indexing architectures.",
        "The vacation request workflow requires coordination between team leads, human resources, and department heads.",
        "Modern systems programming languages like Rust offer high throughput, concurrency safety, and zero-cost abstractions.",
        "Inventory management optimizes the supply chain, minimizes administrative overhead, and improves working capital efficiency.",
        "During the consultation session, key aspects of legal liability, risk assessment, and contract terms were analyzed in detail.",
        "Regular security audits of the IT infrastructure prevent potential vulnerabilities and bolster partner trust.",
        "Proactive maintenance protocols guarantee continuous operation and high availability for manufacturing hardware.",
    ];

    let mut doc = String::with_capacity(3500);
    doc.push_str(&format!("Document ID {} - ", doc_idx));
    for i in 0..35 {
        let template = *sentence_templates
            .get((doc_idx + i) % sentence_templates.len())
            .expect("index in range");
        doc.push_str(template);
        doc.push(' ');
    }
    doc
}

// ANCHOR[contextra-text:TEST-134]
// Testfall `run_profile_10k_documents`: Prüft das Verhalten und Invarianten der Textverarbeitung.
#[tokio::test]
#[ignore = "manuelles Profiling-Harness, 10k Dokumente, nicht Teil des Gates"]
async fn run_profile_10k_documents() {
    println!("\n================================================================================");
    println!("CONTEXTRA-TEXT ALLOCATION PROFILE & BENCHMARK HARNESS (10,000 DOCS)");
    println!("================================================================================");

    const NUM_DOCS: usize = 10_000;

    // --- PHASE 1: Tokenizer direct evaluation (Isolation) ---
    println!("\n--- [1] TOKENIZER DIRECT EVALUATION (10,000 Documents) ---");

    // 1a. German Morphological Tokenizer
    let german_tok = GermanMorphTokenizer::try_new().expect("tokenizer init");
    let mut total_words_de = 0usize;
    let mut total_tokens_de = 0usize;

    // Generate documents first so doc creation allocations aren't counted
    let german_docs: Vec<String> = (0..NUM_DOCS).map(generate_german_doc).collect();
    for doc in &german_docs {
        total_words_de += doc.unicode_words().count();
    }

    reset_stats();
    let start_de_tok = Instant::now();
    for doc in &german_docs {
        let tokens = german_tok.tokenize(doc);
        total_tokens_de += tokens.len();
    }
    let dur_de_tok = start_de_tok.elapsed();
    let (allocs_de_tok, _deallocs_de_tok, bytes_de_tok) = get_stats();

    println!("GERMAN TOKENIZER:");
    println!("  - Documents processed   : {}", NUM_DOCS);
    println!("  - Total words           : {}", total_words_de);
    println!(
        "  - Avg words/doc         : {:.1}",
        total_words_de as f64 / NUM_DOCS as f64
    );
    println!("  - Total tokens generated: {}", total_tokens_de);
    println!("  - Total Allocations     : {}", allocs_de_tok);
    println!(
        "  - Total Bytes Allocated : {} ({:.2} MB)",
        bytes_de_tok,
        bytes_de_tok as f64 / 1_048_576.0
    );
    println!(
        "  - Allocations / Word    : {:.4}",
        allocs_de_tok as f64 / total_words_de as f64
    );
    println!(
        "  - Allocations / Token   : {:.4}",
        allocs_de_tok as f64 / total_tokens_de as f64
    );
    println!(
        "  - Time Elapsed          : {:.3} s",
        dur_de_tok.as_secs_f64()
    );
    println!(
        "  - Tokenizer Throughput  : {:.1} docs/s, {:.1} words/s",
        NUM_DOCS as f64 / dur_de_tok.as_secs_f64(),
        total_words_de as f64 / dur_de_tok.as_secs_f64()
    );

    // 1b. English / Default Tokenizer
    let english_tok = DefaultTokenizer;
    let english_docs: Vec<String> = (0..NUM_DOCS).map(generate_english_doc).collect();
    let mut total_words_en = 0usize;
    let mut total_tokens_en = 0usize;
    for doc in &english_docs {
        total_words_en += doc.unicode_words().count();
    }

    reset_stats();
    let start_en_tok = Instant::now();
    for doc in &english_docs {
        let tokens = english_tok.tokenize(doc);
        total_tokens_en += tokens.len();
    }
    let dur_en_tok = start_en_tok.elapsed();
    let (allocs_en_tok, _deallocs_en_tok, bytes_en_tok) = get_stats();

    println!("\nENGLISH DEFAULT TOKENIZER:");
    println!("  - Documents processed   : {}", NUM_DOCS);
    println!("  - Total words           : {}", total_words_en);
    println!(
        "  - Avg words/doc         : {:.1}",
        total_words_en as f64 / NUM_DOCS as f64
    );
    println!("  - Total tokens generated: {}", total_tokens_en);
    println!("  - Total Allocations     : {}", allocs_en_tok);
    println!(
        "  - Total Bytes Allocated : {} ({:.2} MB)",
        bytes_en_tok,
        bytes_en_tok as f64 / 1_048_576.0
    );
    println!(
        "  - Allocations / Word    : {:.4}",
        allocs_en_tok as f64 / total_words_en as f64
    );
    println!(
        "  - Allocations / Token   : {:.4}",
        allocs_en_tok as f64 / total_tokens_en as f64
    );
    println!(
        "  - Time Elapsed          : {:.3} s",
        dur_en_tok.as_secs_f64()
    );
    println!(
        "  - Tokenizer Throughput  : {:.1} docs/s, {:.1} words/s",
        NUM_DOCS as f64 / dur_en_tok.as_secs_f64(),
        total_words_en as f64 / dur_en_tok.as_secs_f64()
    );

    // --- PHASE 2: Full Inverted Index Ingestion Workload (Index + Storage) ---
    println!("\n--- [2] FULL INVERTED INDEX WORKLOAD (10,000 Documents) ---");

    // 2a. German Index Pipeline
    let storage_de = Arc::new(FastRamStorage::new());
    let index_de =
        InvertedIndex::new_with_language(storage_de.clone(), "de_bench", Language::German);

    reset_stats();
    let start_de_idx = Instant::now();
    for (i, doc) in german_docs.iter().enumerate() {
        let tx = TxId::new((i + 1) as u64);
        let doc_id = DocId::new((i + 1) as _);
        index_de
            .insert(tx, doc_id, doc)
            .await
            .expect("insert succeeds");
        index_de.commit(tx).await.expect("commit succeeds");
    }
    let dur_de_idx = start_de_idx.elapsed();
    let (allocs_de_idx, _deallocs_de_idx, bytes_de_idx) = get_stats();

    println!("GERMAN FULL INDEX PIPELINE:");
    println!("  - Documents indexed     : {}", NUM_DOCS);
    println!("  - Total words indexed   : {}", total_words_de);
    println!("  - Total Allocations     : {}", allocs_de_idx);
    println!(
        "  - Total Bytes Allocated : {} ({:.2} MB)",
        bytes_de_idx,
        bytes_de_idx as f64 / 1_048_576.0
    );
    println!(
        "  - Allocations / Word    : {:.4}",
        allocs_de_idx as f64 / total_words_de as f64
    );
    println!(
        "  - Allocations / Doc     : {:.1}",
        allocs_de_idx as f64 / NUM_DOCS as f64
    );
    println!(
        "  - Time Elapsed          : {:.3} s",
        dur_de_idx.as_secs_f64()
    );
    println!(
        "  - Index Throughput      : {:.1} docs/s, {:.1} words/s",
        NUM_DOCS as f64 / dur_de_idx.as_secs_f64(),
        total_words_de as f64 / dur_de_idx.as_secs_f64()
    );

    // 2b. English Index Pipeline
    let storage_en = Arc::new(FastRamStorage::new());
    let index_en = InvertedIndex::new(storage_en.clone(), "en_bench");

    reset_stats();
    let start_en_idx = Instant::now();
    for (i, doc) in english_docs.iter().enumerate() {
        let tx = TxId::new((i + 1) as u64);
        let doc_id = DocId::new((i + 1) as _);
        index_en
            .insert(tx, doc_id, doc)
            .await
            .expect("insert succeeds");
        index_en.commit(tx).await.expect("commit succeeds");
    }
    let dur_en_idx = start_en_idx.elapsed();
    let (allocs_en_idx, _deallocs_en_idx, bytes_en_idx) = get_stats();

    println!("\nENGLISH FULL INDEX PIPELINE:");
    println!("  - Documents indexed     : {}", NUM_DOCS);
    println!("  - Total words indexed   : {}", total_words_en);
    println!("  - Total Allocations     : {}", allocs_en_idx);
    println!(
        "  - Total Bytes Allocated : {} ({:.2} MB)",
        bytes_en_idx,
        bytes_en_idx as f64 / 1_048_576.0
    );
    println!(
        "  - Allocations / Word    : {:.4}",
        allocs_en_idx as f64 / total_words_en as f64
    );
    println!(
        "  - Allocations / Doc     : {:.1}",
        allocs_en_idx as f64 / NUM_DOCS as f64
    );
    println!(
        "  - Time Elapsed          : {:.3} s",
        dur_en_idx.as_secs_f64()
    );
    println!(
        "  - Index Throughput      : {:.1} docs/s, {:.1} words/s",
        NUM_DOCS as f64 / dur_en_idx.as_secs_f64(),
        total_words_en as f64 / dur_en_idx.as_secs_f64()
    );

    // --- PHASE 3: Search Query Path Evaluation (BM25) ---
    println!("\n--- [3] BM25 SEARCH QUERY EVALUATION (1,000 Queries) ---");
    let queries = [
        "Bundesverfassungsgericht Datenschutzrichtlinie",
        "Arbeitsvertrag Gehalt Urlaubsansprüche",
        "Qualitätsmanagementsystem Auftragsbestätigung",
        "Vektorsuche hybrides Indexing",
        "Lagerbestandsverwaltung Lieferkette",
    ];

    reset_stats();
    let start_search = Instant::now();
    for i in 0..1000 {
        let q = *queries.get(i % queries.len()).expect("index in range");
        let _ = index_de.search(q, 10).await.expect("search succeeds");
    }
    let dur_search = start_search.elapsed();
    let (allocs_search, _deallocs_search, bytes_search) = get_stats();

    println!("BM25 SEARCH (German Index, 1000 Queries):");
    println!("  - Total Allocations     : {}", allocs_search);
    println!(
        "  - Total Bytes Allocated : {} ({:.2} MB)",
        bytes_search,
        bytes_search as f64 / 1_048_576.0
    );
    println!(
        "  - Allocations / Query   : {:.1}",
        allocs_search as f64 / 1000.0
    );
    println!(
        "  - Time Elapsed          : {:.3} ms total ({:.3} ms/query)",
        dur_search.as_secs_f64() * 1000.0,
        dur_search.as_secs_f64()
    );
    println!(
        "  - Query Throughput      : {:.1} QPS",
        1000.0 / dur_search.as_secs_f64()
    );

    println!("\n================================================================================");
}

/// Allocation budget gate for deterministic 500-document workload.
///
/// Measured Baseline (Debug Profile, 500 documents each German & English):
/// - Tokenizer Phase (500 German + 500 English docs):
///   * Measured Allocs: 17,038,512
///   * Measured Bytes : 224,902,066 (~214.48 MB)
/// - Ingestion Phase (500 German docs + 500 English docs into FastRamStorage):
///   * Measured German Allocs: 17,801,956 | Bytes: 1,341,933,250 (~1279.76 MB)
///   * Measured English Allocs: 1,119,381 | Bytes: 930,981,878 (~887.85 MB)
///   * Combined Index Allocs  : 18,921,337 | Bytes: 2,272,915,128 (~2167.62 MB)
/// - BM25 Search Phase (50 queries against German index):
///   * Measured Allocs: 213,400
///   * Measured Bytes : 12,449,980 (~11.87 MB)
///
/// Chosen Upper Bounds with Margin (Regel 9: Messen vor Behaupten):
/// - Tokenizer: 22,000,000 allocs (+29.1% headroom), 300,000,000 bytes (~286 MB, +33.4% headroom)
/// - Index Pipeline: 24,000,000 allocs (+26.8% headroom), 2,900,000,000 bytes (~2.70 GB, +27.6% headroom)
/// - BM25 Search: 300,000 allocs (+40.6% headroom), 18,000,000 bytes (~17.17 MB, +44.6% headroom)
#[tokio::test]
async fn alloc_budget_gate() {
    const NUM_DOCS: usize = 500;

    // Selbsttest des Zählers: eigene Allokationen müssen ankommen, sonst wären alle Budgets trivial erfüllt.
    reset_stats();
    let probe = std::hint::black_box(Vec::<u8>::with_capacity(4096));
    assert!(
        get_stats().2 >= 4096,
        "Zähler erfasst den eigenen Thread nicht"
    );
    drop(probe);

    let german_tok = GermanMorphTokenizer::try_new().expect("tokenizer init");
    let german_docs: Vec<String> = (0..NUM_DOCS).map(generate_german_doc).collect();
    let english_tok = DefaultTokenizer;
    let english_docs: Vec<String> = (0..NUM_DOCS).map(generate_english_doc).collect();

    // --- PHASE 1: Tokenizer Budget Gate ---
    reset_stats();
    for doc in &german_docs {
        let _ = german_tok.tokenize(doc);
    }
    for doc in &english_docs {
        let _ = english_tok.tokenize(doc);
    }
    let (allocs_tok, _, bytes_tok) = get_stats();

    const MAX_TOKENIZER_ALLOCS: u64 = 22_000_000;
    const MAX_TOKENIZER_BYTES: u64 = 300_000_000;
    assert!(
        allocs_tok <= MAX_TOKENIZER_ALLOCS,
        "Tokenizer allocations ({}) exceeded budget limit ({})",
        allocs_tok,
        MAX_TOKENIZER_ALLOCS
    );
    assert!(
        bytes_tok <= MAX_TOKENIZER_BYTES,
        "Tokenizer byte volume ({}) exceeded budget limit ({})",
        bytes_tok,
        MAX_TOKENIZER_BYTES
    );

    // --- PHASE 2: Inverted Index Pipeline Budget Gate ---
    let storage_de = Arc::new(FastRamStorage::new());
    let index_de =
        InvertedIndex::new_with_language(storage_de.clone(), "de_gate", Language::German);

    let storage_en = Arc::new(FastRamStorage::new());
    let index_en = InvertedIndex::new(storage_en.clone(), "en_gate");

    reset_stats();
    for (i, doc) in german_docs.iter().enumerate() {
        let tx = TxId::new((i + 1) as u64);
        let doc_id = DocId::new((i + 1) as _);
        index_de
            .insert(tx, doc_id, doc)
            .await
            .expect("insert succeeds");
        index_de.commit(tx).await.expect("commit succeeds");
    }
    for (i, doc) in english_docs.iter().enumerate() {
        let tx = TxId::new((i + 1) as u64);
        let doc_id = DocId::new((i + 1) as _);
        index_en
            .insert(tx, doc_id, doc)
            .await
            .expect("insert succeeds");
        index_en.commit(tx).await.expect("commit succeeds");
    }
    let (allocs_idx, _, bytes_idx) = get_stats();

    const MAX_INDEX_ALLOCS: u64 = 24_000_000;
    // `docid-128` verbreitert jedes Posting; gemessen 3_650_338_210 B (Debug, 2026-12-05).
    const MAX_INDEX_BYTES: u64 = if cfg!(feature = "docid-128") {
        4_600_000_000
    } else {
        2_900_000_000
    };
    assert!(
        allocs_idx <= MAX_INDEX_ALLOCS,
        "Index pipeline allocations ({}) exceeded budget limit ({})",
        allocs_idx,
        MAX_INDEX_ALLOCS
    );
    assert!(
        bytes_idx <= MAX_INDEX_BYTES,
        "Index pipeline byte volume ({}) exceeded budget limit ({})",
        bytes_idx,
        MAX_INDEX_BYTES
    );

    // --- PHASE 3: BM25 Search Budget Gate ---
    let queries = [
        "Bundesverfassungsgericht Datenschutzrichtlinie",
        "Arbeitsvertrag Gehalt Urlaubsansprüche",
        "Qualitätsmanagementsystem Auftragsbestätigung",
        "Vektorsuche hybrides Indexing",
        "Lagerbestandsverwaltung Lieferkette",
    ];
    reset_stats();
    for i in 0..50 {
        let q = *queries.get(i % queries.len()).expect("index in range");
        let _ = index_de.search(q, 10).await.expect("search succeeds");
    }
    let (allocs_search, _, bytes_search) = get_stats();

    const MAX_SEARCH_ALLOCS: u64 = 300_000;
    const MAX_SEARCH_BYTES: u64 = 18_000_000;
    assert!(
        allocs_search <= MAX_SEARCH_ALLOCS,
        "Search allocations ({}) exceeded budget limit ({})",
        allocs_search,
        MAX_SEARCH_ALLOCS
    );
    assert!(
        bytes_search <= MAX_SEARCH_BYTES,
        "Search byte volume ({}) exceeded budget limit ({})",
        bytes_search,
        MAX_SEARCH_BYTES
    );
}
