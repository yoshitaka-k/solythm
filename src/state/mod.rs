mod token;

pub(crate) use token::ErrorToken;
pub(crate) use token::MainToken;
pub(crate) use token::LythmToken;
pub(crate) use token::HistoryToken;
pub(crate) use token::SettingToken;

use crate::{config, lang, solythm, update};

/// 気持ちよさ指数のデフォルト値
pub(crate) const DEFAULT_SCORE: u32 = 0;
/// 気持ちよさ指数の最小値
const MIN_SCORE: u32 = 0;
/// 気持ちよさ指数の最大値
const MAX_SCORE: u32 = 5;
/// 気持ちよさ指数の範囲
pub(crate) const SCORE_RANGE: std::ops::RangeInclusive<u32> = MIN_SCORE..=MAX_SCORE;

/// アプリケーションの状態
pub(crate) struct State {
    pub config: config::Config,
    pub main_token: MainToken,
    pub lythm_token: LythmToken,
    pub history_token: HistoryToken,
    pub setting_token: SettingToken,
    pub update_token: update::UpdateToken,
    pub error_token: ErrorToken,
    pub solythm: solythm::Solythm,
}

/// ジョブ
pub(crate) struct Jobs {
    pub update_job: update::UpdateJob,
}

/// メインウィンドウのタブ
#[derive(PartialEq)]
pub(crate) enum MainTab {
    Lythm,
    History,
}
impl std::fmt::Display for MainTab {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MainTab::Lythm => write!(f, "{}", lang::current().main.lythm),
            MainTab::History => write!(f, "{}", lang::current().main.history),
        }
    }
}

/// 設定ウィンドウのタブ
/// * `General` - 一般
/// * `About` - アバウト
#[derive(PartialEq)]
pub(crate) enum SettingTab {
    General,
    About,
}
impl std::fmt::Display for SettingTab {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SettingTab::General => write!(f, "{}", lang::current().setting.general),
            SettingTab::About => write!(f, "{}", lang::current().setting.about),
        }
    }
}

/// 選択している日付の状態
#[derive(Clone, Default)]
pub(crate) struct SelectedState {
    pub year: i16,
    pub month: i8,
    pub day: i8,
    pub setup: bool,
}
