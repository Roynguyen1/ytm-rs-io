//! iOS has no tray / menu bar: "Close to tray" always reports itself unsupported.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmd {
    Show,
    Toggle,
    PlayPause,
    Next,
    Prev,
    Recognize,
    Quit,
}

#[derive(Debug)]
pub struct Unsupported(pub String);

impl std::fmt::Display for Unsupported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Unsupported {}

pub struct Tray;

impl Tray {
    pub fn new(_icon: &crate::appicon::Variant, _wake: impl Fn() + Send + Sync + Clone + 'static) -> anyhow::Result<Self> {
        Err(Unsupported("iOS has no tray".to_owned()).into())
    }

    pub fn set_shown(&mut self, _shown: bool) {}

    pub fn set_now(&mut self, _song: Option<(&str, &str)>, _playing: bool) {}
}

pub fn take() -> Vec<Cmd> {
    Vec::new()
}
