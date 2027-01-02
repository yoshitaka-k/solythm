use serde::{Deserialize, Serialize};
use crate::lang;
use crate::state::{
    DEFAULT_SCORE,
};

/// メインウィンドウを表示するためのデータ
pub(crate) struct MainState {
    pub date: jiff::civil::Date,
    pub score: u32,
}
impl MainState {
    pub fn new() -> Self {
        Self {
            date: jiff::Zoned::now().date(),
            score: DEFAULT_SCORE,
        }
    }
}

/// 削除確認モーダルを表示するための状態
pub(crate) enum RemoveAllStep {
    Close,
    Confirm,
    Completed,
}

/// インポート確認モーダルを表示するための状態
#[derive(Debug)]
pub(crate) enum ImportStep {
    Close,
    Confirm { mode: ImportMode },
    Completed,
    NotFound,
}

/// エクスポート完了モーダルを表示するための状態
#[derive(Debug)]
pub(crate) enum ExportStep {
    Close,
    Completed,
}

/// インポート方式を選択するための状態
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum ImportMode {
    Append,
    Replace,
}
impl std::fmt::Display for ImportMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ImportMode::Append => write!(f, "{}", lang::current().setting_data.append),
            ImportMode::Replace => write!(f, "{}", lang::current().setting_data.replace),
        }
    }
}
