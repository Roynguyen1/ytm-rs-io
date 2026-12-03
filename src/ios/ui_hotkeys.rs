//! iOS: no system-wide shortcuts. The settings section and the polling are no-ops.

use std::path::Path;

use egui::Ui;

use super::App;

pub(super) struct State;

impl State {
    pub(super) fn new(_data_dir: &Path) -> Self {
        State
    }

    pub(super) fn capturing(&self) -> bool {
        false
    }
}

pub(super) fn poll(_app: &mut App, _ctx: &egui::Context, _frame: &eframe::Frame) {}

pub(super) fn capture_dialog(_app: &mut App, _ctx: &egui::Context) {}

pub(super) fn settings_section(_app: &mut App, _ui: &mut Ui) {}
