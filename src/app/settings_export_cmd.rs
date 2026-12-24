use super::*;
use crate::features::export::adapter;
use crate::ui::toolbar::{Command, ExportView, Panel};

impl App {
    pub(super) fn settings_export_cmd(&mut self, c: &Command) -> bool {
        match c {
            Command::OpenExportOutput(index) => self.open_export_output(*index, false),
            Command::AddExportPresetOutput(key) => self.add_export_preset_output(key),
            Command::AddExportCustomOutput => self.open_export_output(0, true),
            _ => return false,
        }
        true
    }
    pub(super) fn open_export_output(&mut self, index: usize, add_custom: bool) {
        adapter::open_output_detail(&mut self.bar, index, add_custom);
        if self.bar.export.view != ExportView::Detail {
            return;
        }
        self.refresh_export_issues();
        self.bar.export.large = false;
        self.bar.panel = Panel::Settings;
        self.bar.group = crate::ui::toolbar::EXPORT_GROUP;
        self.bar.folded = false;
        self.bar.notice_at = None;
    }
    pub(super) fn add_export_preset_output(&mut self, key: &str) {
        if adapter::add_menu_output(&mut self.bar, key) {
            self.refresh_export_issues();
        }
    }
}
