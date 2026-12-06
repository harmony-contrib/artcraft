//! eframe and system fonts for an embedded OpenHarmony Ability.
#![cfg(target_env = "ohos")]

use std::sync::Arc;

pub use eframe;
use eframe::egui::{FontData, FontDefinitions};

/// Appends the system CJK fallbacks to every font family the app registered.
pub fn add_system_fonts(fonts: &mut FontDefinitions) {
  for (name, path) in [("HarmonyOS Sans SC", "/system/fonts/HarmonyOS_Sans_SC.ttf"), ("HarmonyOS Sans TC", "/system/fonts/HarmonyOS_Sans_TC.ttf"), ("HarmonyOS Sans", "/system/fonts/HarmonyOS_Sans.ttf")] {
    if let Ok(bytes) = std::fs::read(path) {
      fonts.font_data.insert(name.to_owned(), Arc::new(FontData::from_owned(bytes)));
      // Include CJK in every custom weight/display family as well as the default families.
      for stack in fonts.families.values_mut() {
        stack.push(name.to_owned());
      }
    }
  }
}
