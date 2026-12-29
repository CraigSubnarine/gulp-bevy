// What you've reached is kept in the browser, so starters you've opened stay open.
use bevy::prelude::*;

use crate::game::Progress;

const KEY: &str = "gulp-bevy-progress";

#[cfg(target_arch = "wasm32")]
fn store() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

pub fn load() -> Progress {
    #[cfg(target_arch = "wasm32")]
    if let Some(text) = store().and_then(|s| s.get_item(KEY).ok()?) {
        let mut parts = text.split(',').map(|p| p.parse::<u32>().unwrap_or(0));
        let mut next = || parts.next().unwrap_or(0);
        return Progress { best_level: next(), apex_beaten: next() > 0, portals: next() };
    }
    Progress::default()
}

pub fn save(progress: Res<Progress>) {
    if !progress.is_changed() {
        return;
    }
    let _text = format!("{},{},{}", progress.best_level, progress.apex_beaten as u32, progress.portals);
    #[cfg(target_arch = "wasm32")]
    if let Some(s) = store() {
        let _ = s.set_item(KEY, &_text); // private browsing may refuse: the game carries on
    }
    let _ = KEY;
}
