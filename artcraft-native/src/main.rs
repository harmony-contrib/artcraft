#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! ArtCraft, natively: an egui desktop app over the ArtCraft API (no Tauri, no webview).

#[cfg(target_env = "ohos")]
fn main() -> Result<(), &'static str> {
  Err("Launch ArtCraft from an OpenHarmony Ability using ArtcraftApp::with_branding.")
}

#[cfg(not(target_env = "ohos"))]
fn main() -> eframe::Result {
  use artcraft_native::ArtcraftApp;

  const APP_ID: &str = "ai.artcraft.native";

  env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
  let mut viewport = egui::ViewportBuilder::default().with_title("ArtCraft").with_app_id(APP_ID).with_inner_size([1440.0, 900.0]).with_min_inner_size([960.0, 640.0]);
  if let Some(icon) = app_icon() {
    viewport = viewport.with_icon(icon);
  }
  // The app draws its own title bar; macOS keeps its traffic lights over it.
  viewport = if cfg!(target_os = "macos") { viewport.with_fullsize_content_view(true).with_titlebar_shown(false).with_title_shown(false) } else { viewport.with_decorations(false) };
  let options = eframe::NativeOptions { viewport, renderer: eframe::Renderer::Glow, persist_window: true, ..Default::default() };
  eframe::run_native("ArtCraft", options, Box::new(|cc| Ok(Box::new(ArtcraftApp::new(cc)))))
}

/// The window and taskbar icon.
#[cfg(not(target_env = "ohos"))]
fn app_icon() -> Option<egui::IconData> {
  const ICON: &[u8] = artcraft_native::Branding::UPSTREAM.icon_png;
  let rgba = image::load_from_memory(ICON).ok()?.into_rgba8();
  Some(egui::IconData { width: rgba.width(), height: rgba.height(), rgba: rgba.into_raw() })
}
