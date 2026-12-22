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

/// データ削除確認モーダルを表示するためのトークン
pub(crate) struct RemoveAllToken {
    pub open: bool,
}
impl RemoveAllToken {
    pub fn new() -> Self {
        Self { open: false }
    }
}

/// 設定ウィンドウを表示するためのデータ
pub(crate) struct SettingToken {
    pub open: bool,
    pub pos: Option<egui::Pos2>,
    pub tab: state::SettingTab,
    pub update: update::UpdateToken,
    pub remove_all: RemoveAllToken,
}
impl SettingToken {
    pub fn new() -> Self {
        Self {
            open: false,
            pos: None,
            tab: state::SettingTab::General,
            update: update::UpdateToken::new(),
            remove_all: RemoveAllToken::new(),
        }
    }
}
