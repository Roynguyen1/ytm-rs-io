//! iOS: no second webview window (and no child process to run one in). Sign-in needs an
//! in-process WKWebView, which isn't built yet, so every attempt reports that plainly.
//! Signed-out browsing and playback are unaffected.

use std::path::PathBuf;

#[derive(Clone, Copy)]
pub enum Site {
    Google,
    Spotify,
}

pub enum Outcome {
    Cookie(String),
    Cancelled,
    Failed(String),
}

pub const FLAG: &str = "--login";
pub const SPOTIFY_FLAG: &str = "--login-spotify";

pub fn spawn(_site: Site, _profile_dir: PathBuf, done: impl FnOnce(Outcome) + Send + 'static) {
    done(Outcome::Failed("signing in isn't available in the iOS version yet".to_owned()));
}

pub fn webkit_env(_cmd: &mut std::process::Command) {}

pub fn child_main(_site: Site, _profile_dir: PathBuf) {}

/// Delete the sign-in profile folder (same as the desktop one, minus the webview).
pub fn forget(profile_dir: &std::path::Path) {
    let _ = std::fs::remove_dir_all(profile_dir);
}
