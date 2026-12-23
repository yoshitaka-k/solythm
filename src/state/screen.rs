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
