use crate::error;
use crate::state::{
    MainTab, SettingTab,
    DEFAULT_SCORE,
    SelectedState,
};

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

/// メイン画面で日付と指数を管理するためのデータ
pub(crate) struct LythmToken {
    pub score: u32,
    pub date: jiff::civil::Date,
}
impl LythmToken {
    pub fn new() -> Self {
        Self {
            score: DEFAULT_SCORE,
            date: jiff::Zoned::now().date(),
        }
    }
}

/// 履歴画面で選択日付を管理するためのデータ
pub(crate) struct HistoryToken {
    pub selected_state: SelectedState,
}
impl HistoryToken {
    pub fn new() -> Self {
        Self {
            selected_state: SelectedState {
                year: 0,
                month: 0,
                day: 0,
                setup: false,
            },
        }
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
