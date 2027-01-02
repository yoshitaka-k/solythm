use crate::{state, error, update};

/// エラーモーダルを表示するためのトークン
pub(crate) struct ErrorToken {
    pub open: bool,
    pub value: Option<error::SolythmError>,
}
impl ErrorToken {
    pub fn new() -> Self {
        Self {
            open: false,
            value: None,
        }
    }

    /// エラーモーダルをリセット
    pub fn reset(&mut self) {
        self.open = false;
        self.value = None;
    }
}

/// 削除確認モーダルを表示するためのトークン
pub(crate) struct RemoveToken {
    pub open: bool,
    pub id: Option<u32>,
}
impl RemoveToken {
    pub fn new() -> Self {
        Self {
            open: false,
            id: None,
        }
    }
}

/// 設定ウィンドウを表示するためのデータ
pub(crate) struct SettingToken {
    pub open: bool,
    pub pos: Option<egui::Pos2>,
    pub tab: state::SettingTab,
    pub error: ErrorToken,
    pub update: update::UpdateToken,
    pub remove_step: state::RemoveAllStep,
    pub import_step: state::ImportStep,
    pub import_mode: state::ImportMode,
    pub export_step: state::ExportStep,
}
impl SettingToken {
    pub fn new() -> Self {
        Self {
            open: false,
            pos: None,
            tab: state::SettingTab::General,
            error: ErrorToken::new(),
            update: update::UpdateToken::new(),
            remove_step: state::RemoveAllStep::Close,
            import_step: state::ImportStep::Close,
            import_mode: state::ImportMode::Append,
            export_step: state::ExportStep::Close,
        }
    }
}
