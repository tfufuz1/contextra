//! Worker gegen eine echte Datenbank in einem eigenen Temp-Verzeichnis.

use contextra_gui::api::{CmdId, Command, Event, Reply};
use contextra_gui::backend::facade::FacadeBackend;
use contextra_gui::worker::{spawn, WorkerHandle, SHUTDOWN_TIMEOUT};
use contextra_gui::GuiError;

fn open(dir: &std::path::Path) -> Result<WorkerHandle, GuiError> {
    let dir = dir.to_path_buf();
    spawn(
        move || async move { FacadeBackend::open(&dir).await },
        || {},
    )
}

#[test]
fn opens_locks_lists_and_releases_on_shutdown() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;

    let mut first = open(dir.path())?;
    let opened = first.blocking_event();
    assert!(matches!(opened, Some(Event::Opened(_))), "{opened:?}");

    let mut second = open(dir.path())?;
    let blocked = second.blocking_event();
    assert!(
        matches!(blocked, Some(Event::OpenFailed(GuiError::Locked { .. }))),
        "{blocked:?}"
    );
    second.shutdown(SHUTDOWN_TIMEOUT)?;

    first.send(Command::ListCollections { id: CmdId(1) })?;
    let listed = first.blocking_event();
    assert!(
        matches!(
            listed,
            Some(Event::Done {
                result: Ok(Reply::Collections(_)),
                ..
            })
        ),
        "{listed:?}"
    );
    first.shutdown(SHUTDOWN_TIMEOUT)?;

    let mut third = open(dir.path())?;
    let reopened = third.blocking_event();
    assert!(matches!(reopened, Some(Event::Opened(_))), "{reopened:?}");
    third.shutdown(SHUTDOWN_TIMEOUT)?;
    Ok(())
}

// ---------------------------------------------------------------------------------------
// G.1: Lesen (Suche, Dokument) gegen eine echte Datenbank.
// ---------------------------------------------------------------------------------------

use contextra_gui::api::{SearchLimit, SearchMode};

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// Schreibt Dokumente ohne Embedder (expliziter Vektor) und schließt die Datenbank,
/// damit der Worker die Sperre erhält.
fn seed(dir: &std::path::Path, collection: &str, docs: &[(&str, &str, &str)]) -> TestResult {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async {
        let db = contextra::open(dir).await?;
        let tenant = contextra_types::TenantId::try_new(1).map_err(|_| "tenant")?;
        let col = db.collection_for_tenant(collection, tenant).await?;
        let mut vector = vec![0.0_f32; contextra::ContextraConfig::default().dimension];
        if let Some(first) = vector.first_mut() {
            *first = 1.0;
        }
        for (id, text, source) in docs {
            let meta = format!(r#"{{"text":"{text}","source":"{source}"}}"#).parse()?;
            col.insert(id, &vector, Some(meta)).await?;
        }
        db.close().await?;
        Ok::<(), Box<dyn std::error::Error>>(())
    })
}

fn call(worker: &mut WorkerHandle, command: Command) -> Result<Reply, GuiError> {
    worker.send(command)?;
    match worker.blocking_event() {
        Some(Event::Done { result, .. }) => result,
        // Ein anderes Ereignis ist ein Testfehler und wird als `Internal` gemeldet.
        _ => Err(GuiError::Internal),
    }
}

fn opened(dir: &std::path::Path) -> Result<WorkerHandle, Box<dyn std::error::Error>> {
    let mut worker = open(dir)?;
    let event = worker.blocking_event();
    assert!(matches!(event, Some(Event::Opened(_))), "{event:?}");
    Ok(worker)
}

#[test]
fn gui_a1_empty_database_starts_in_bm25_only_mode_without_error() -> TestResult {
    let dir = tempfile::tempdir()?;
    let mut worker = open(dir.path())?;
    match worker.blocking_event() {
        Some(Event::Opened(health)) => {
            assert_eq!(health.search_mode, Some(SearchMode::Bm25Only));
        }
        other => return Err(format!("unerwartet: {other:?}").into()),
    }
    worker.shutdown(SHUTDOWN_TIMEOUT)?;
    Ok(())
}

#[test]
fn search_finds_seeded_document_by_keyword_and_reports_source() -> TestResult {
    let dir = tempfile::tempdir()?;
    seed(
        dir.path(),
        "notes",
        &[
            ("doc-1", "the lighthouse keeper logs storms", "logbook.md"),
            ("doc-2", "quarterly budget for the harbour", "budget.md"),
        ],
    )?;
    let mut worker = opened(dir.path())?;
    let limit = SearchLimit::new(10).ok_or("limit")?;

    let reply = call(
        &mut worker,
        Command::Search {
            id: CmdId(1),
            collection: "notes".into(),
            query: "lighthouse".into(),
            limit,
        },
    )?;
    let Reply::Hits(hits) = reply else {
        return Err("keine Treffer-Antwort".into());
    };
    assert_eq!(
        hits.first().map(|h| h.id.as_str()),
        Some("doc-1"),
        "{hits:?}"
    );
    assert_eq!(
        hits.first().and_then(|h| h.source.as_deref()),
        Some("logbook.md")
    );
    assert!(hits.iter().all(|h| h.collection == "notes"));
    worker.shutdown(SHUTDOWN_TIMEOUT)?;
    Ok(())
}

#[test]
fn unknown_collection_is_not_found_and_is_not_created() -> TestResult {
    let dir = tempfile::tempdir()?;
    seed(dir.path(), "notes", &[("doc-1", "alpha beta", "a.md")])?;
    let mut worker = opened(dir.path())?;
    let limit = SearchLimit::new(5).ok_or("limit")?;

    let search = call(
        &mut worker,
        Command::Search {
            id: CmdId(1),
            collection: "ghost".into(),
            query: "alpha".into(),
            limit,
        },
    );
    assert!(matches!(search, Err(GuiError::NotFound)), "{search:?}");
    let document = call(
        &mut worker,
        Command::GetDocument {
            id: CmdId(2),
            collection: "ghost".into(),
            doc_id: "doc-1".into(),
        },
    );
    assert!(matches!(document, Err(GuiError::NotFound)), "{document:?}");

    // GU-5: Lesen darf keine Collection anlegen.
    let listed = call(&mut worker, Command::ListCollections { id: CmdId(3) })?;
    let Reply::Collections(collections) = listed else {
        return Err("keine Collection-Antwort".into());
    };
    assert!(
        collections.iter().all(|c| c.name != "ghost"),
        "{collections:?}"
    );
    worker.shutdown(SHUTDOWN_TIMEOUT)?;
    Ok(())
}

#[test]
fn document_is_read_from_snapshot_and_missing_one_is_none() -> TestResult {
    let dir = tempfile::tempdir()?;
    seed(
        dir.path(),
        "notes",
        &[("doc-1", "the lighthouse keeper", "logbook.md")],
    )?;
    let mut worker = opened(dir.path())?;

    let found = call(
        &mut worker,
        Command::GetDocument {
            id: CmdId(1),
            collection: "notes".into(),
            doc_id: "doc-1".into(),
        },
    )?;
    let Reply::Document(Some(view)) = found else {
        return Err("Dokument fehlt".into());
    };
    assert_eq!(
        (view.collection.as_str(), view.id.as_str()),
        ("notes", "doc-1")
    );
    assert!(
        view.metadata
            .as_deref()
            .is_some_and(|m| m.contains("logbook.md")),
        "{view:?}"
    );

    let missing = call(
        &mut worker,
        Command::GetDocument {
            id: CmdId(2),
            collection: "notes".into(),
            doc_id: "nope".into(),
        },
    )?;
    assert!(matches!(missing, Reply::Document(None)), "{missing:?}");
    worker.shutdown(SHUTDOWN_TIMEOUT)?;
    Ok(())
}
