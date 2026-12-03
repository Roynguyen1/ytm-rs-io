//! iOS: the Better Lyrics challenge needs a webview window; not built yet, so lyrics
//! from that API report a failed verification and the app falls back to its other sources.

use std::path::PathBuf;

pub const FLAG: &str = "--turnstile";

pub fn obtain(_profile_dir: PathBuf) -> anyhow::Result<String> {
    anyhow::bail!("lyrics verification isn't available in the iOS version yet")
}

pub fn child_main(_profile_dir: PathBuf) {}
