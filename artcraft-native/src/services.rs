//! Optional platform services supplied by an embedding host (such as OpenHarmony).

use std::path::PathBuf;
use std::sync::{Arc, mpsc};

/// What a host-provided non-blocking file dialog should pick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileDialogKind {
  Open,
  OpenMany,
  Save,
  Folder,
}

/// One file-type filter for a host-provided file dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileDialogFilter {
  pub name: String,
  pub extensions: Vec<String>,
}

/// Non-blocking file-dialog request handed to [`Services::file_dialog`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileDialogRequest {
  pub kind: FileDialogKind,
  pub title: Option<String>,
  pub filters: Vec<FileDialogFilter>,
  pub directory: Option<PathBuf>,
  pub file_name: Option<String>,
}

/// Asynchronous result of [`Services::file_dialog`]: `Ok(paths)` (empty = cancelled) or `Err(message)`.
pub type FileDialogAnswer = Result<Vec<PathBuf>, String>;

/// Non-blocking file-dialog handler supplied by an embedding host (e.g. OpenHarmony `FilesPlugin`).
pub type FileDialogFn = Box<dyn Fn(FileDialogRequest) -> mpsc::Receiver<FileDialogAnswer>>;

/// External URL opener supplied by an embedding host (e.g. OpenHarmony `UrlClient`).
pub type OpenUrlFn = Arc<dyn Fn(&str) -> Result<(), String> + Send + Sync>;

/// Optional platform services supplied by an embedding host.
#[derive(Default)]
pub struct Services {
  /// Non-blocking file picker service polled on later frames without blocking the UI thread.
  pub file_dialog: Option<FileDialogFn>,
  /// External URL opener; when `None`, falls back to `egui::Context::open_url`.
  pub open_url: Option<OpenUrlFn>,
}

fn open_url_slot_id() -> egui::Id {
  egui::Id::unique("artcraft-native-open-url-hook")
}

/// Installs or clears the host URL opener on `ctx` so UI components and background tasks share it.
pub(crate) fn sync_open_url(ctx: &egui::Context, opener: Option<OpenUrlFn>) {
  ctx.data_mut(|data| {
    let _ = data.insert_temp(open_url_slot_id(), opener);
  });
}

/// Returns whether a host URL opener is currently installed on `ctx`.
pub(crate) fn has_open_url(ctx: &egui::Context) -> bool {
  ctx.data(|data| data.get_temp::<Option<OpenUrlFn>>(open_url_slot_id()).flatten().is_some())
}

/// Opens `url` via the host [`Services::open_url`] hook if installed, else via `ctx.open_url`.
pub(crate) fn open_url(ctx: &egui::Context, url: &str) -> Result<(), String> {
  if let Some(handler) = ctx.data(|data| data.get_temp::<Option<OpenUrlFn>>(open_url_slot_id()).flatten()) {
    handler(url)
  } else {
    ctx.open_url(egui::OpenUrl::new_tab(url));
    Ok(())
  }
}

/// Like [`open_url`], logging any host error rather than propagating it.
pub(crate) fn open_url_or_log(ctx: &egui::Context, url: &str) {
  if let Err(err) = open_url(ctx, url) {
    log::warn!("Couldn't open URL {url}: {err}");
  }
}
