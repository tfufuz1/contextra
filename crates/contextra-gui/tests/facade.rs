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
