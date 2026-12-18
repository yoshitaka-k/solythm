use crate::error;
use crate::state::{MainTab, SettingTab};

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

/// メインウィンドウを表示するためのデータ
pub(crate) struct MainToken {
    pub tab: MainTab,
}
impl MainToken {
    pub fn new() -> Self {
        Self {
            tab: MainTab::Lythm,
        }
    }
}

/// 設定ウィンドウを表示するためのデータ
pub(crate) struct SettingToken {
    pub open: bool,
    pub pos: Option<egui::Pos2>,
    pub tab: SettingTab,
}
impl SettingToken {
    pub fn new() -> Self {
        Self {
            open: false,
            pos: None,
            tab: SettingTab::General,
        }
    }
}
