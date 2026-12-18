//! Embeddable ArtCraft UI. Hosts can supply their own identity and writable data directory
//! with [`ArtcraftApp::with_branding`] and run it as an [`eframe::App`].

#[cfg(target_env = "ohos")]
use artcraft_native_ohos::eframe;
#[cfg(not(target_env = "ohos"))]
use eframe;

mod app;
mod backend;
mod branding;
mod feed;
mod models;
mod overlays;
mod pages;
mod prompt_box;
mod services;
mod shell;
mod theme;
mod ui;

pub use app::ArtcraftApp;
pub use branding::Branding;
pub use services::{FileDialogAnswer, FileDialogFilter, FileDialogFn, FileDialogKind, FileDialogRequest, OpenUrlFn, Services};
