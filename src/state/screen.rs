use crate::state::{
    DEFAULT_SCORE,
};

/// メインウィンドウを表示するためのデータ
pub(crate) struct MainState {
    pub lythm: LythmState,
    pub history: HistoryState,
}
impl MainState {
    pub fn new() -> Self {
        Self {
            lythm: LythmState {
                date: jiff::Zoned::now().date(),
                score: DEFAULT_SCORE,
            },
            history: HistoryState {
                year: 0,
                month: 0,
                day: 0,
                setup: false,
            },
        }
    }
}

/// メイン画面で日付と指数を管理するためのデータ
#[derive(Debug,Clone, Default)]
pub(crate) struct LythmState {
    pub date: jiff::civil::Date,
    pub score: u32,
}

/// 選択している日付の状態
#[derive(Debug,Clone, Default)]
pub(crate) struct HistoryState {
    pub year: i16,
    pub month: i8,
    pub day: i8,
    pub setup: bool,
}
