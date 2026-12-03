//! eframe-Anwendung: zeichnet [`UiState`], sendet Commands. Ruft nie blockierend die Datenbank.

use eframe::egui;

use crate::actions::{Dispatcher, UiAction};
use crate::backend::facade::FacadeBackend;
use crate::backend::Backend;
use crate::error::GuiError;
use crate::state::{DbState, Notice, UiState};
use crate::worker::{self, WorkerHandle, SHUTDOWN_TIMEOUT};
use crate::{text, views, GuiOptions};

struct App {
    worker: Option<WorkerHandle>,
    state: UiState,
    dispatcher: Dispatcher,
    view: views::ViewState,
    data_dir: String,
    demo: bool,
    loaded: bool,
}

/// Öffnet das Fenster.
pub(crate) fn run(options: GuiOptions) -> Result<(), GuiError> {
    #[cfg(not(feature = "mock"))]
    if options.demo {
        return Err(GuiError::Rejected(
            "Demo-Modus braucht das Feature `mock`".into(),
        ));
    }
    eframe::run_native(
        "Contextra",
        eframe::NativeOptions::default(),
        Box::new(move |cc| Ok(Box::new(App::new(&cc.egui_ctx, options)?))),
    )
    .map_err(|e| GuiError::Window(e.to_string()))
}

fn start<B, F, Fut>(ctx: &egui::Context, open: F) -> Result<WorkerHandle, GuiError>
where
    B: Backend,
    F: FnOnce() -> Fut + Send + 'static,
    Fut: std::future::Future<Output = Result<B, GuiError>>,
{
    let ctx = ctx.clone();
    worker::spawn(open, move || ctx.request_repaint())
}

impl App {
    fn new(ctx: &egui::Context, options: GuiOptions) -> Result<Self, GuiError> {
        let data_dir = options.data_dir.display().to_string();
        let demo = options.demo;
        #[cfg(feature = "mock")]
        let worker = if demo {
            start(ctx, || async {
                Ok(crate::backend::mock::MockBackend::demo())
            })?
        } else {
            let dir = options.data_dir;
            start(ctx, move || async move { FacadeBackend::open(&dir).await })?
        };
        #[cfg(not(feature = "mock"))]
        let worker = {
            let dir = options.data_dir;
            start(ctx, move || async move { FacadeBackend::open(&dir).await })?
        };
        Ok(Self {
            worker: Some(worker),
            state: UiState::default(),
            dispatcher: Dispatcher::default(),
            view: views::ViewState::default(),
            data_dir,
            demo,
            loaded: false,
        })
    }

    fn act(&mut self, action: UiAction) {
        let Some(worker) = self.worker.as_ref() else {
            return;
        };
        match self.dispatcher.dispatch(&mut self.state, action) {
            Ok(commands) => {
                for command in commands {
                    if let Err(e) = worker.send(command) {
                        self.state.notice = Some(Notice::Error(e));
                    }
                }
            }
            Err(rejected) => {
                self.state.notice = Some(Notice::Error(GuiError::Rejected(
                    views::rejection_text(rejected).into(),
                )));
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        while let Some(event) = self.worker.as_mut().and_then(WorkerHandle::try_event) {
            self.state.apply(event);
        }
        if !self.loaded && matches!(self.state.db, DbState::Ready(_)) {
            self.loaded = true;
            self.act(UiAction::Refresh);
        }

        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            views::header(ui, &self.state, &self.data_dir);
            if self.demo {
                ui.strong(text::DEMO);
            }
        });
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| views::status(ui, &self.state));
        let mut actions = Vec::new();
        egui::SidePanel::left("collections")
            .show(ctx, |ui| views::collections(ui, &self.state, &mut actions));
        egui::CentralPanel::default().show(ctx, |ui| {
            views::main_area(ui, &self.state, &mut self.view, &mut actions);
        });
        for action in actions {
            self.act(action);
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(worker) = self.worker.take() {
            self.state.db = DbState::Closing;
            if let Err(e) = worker.shutdown(SHUTDOWN_TIMEOUT) {
                eprintln!("contextra gui: {e}");
            }
        }
    }
}
