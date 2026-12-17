mod token;

pub(crate) use token::ErrorToken;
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
    pub setting_token: SettingToken,
    pub update_token: update::UpdateToken,
    pub error_token: ErrorToken,
    pub solythm: solythm::Solythm,
    pub date: jiff::civil::Date,
    pub score: u32,
}

/// ジョブ
pub(crate) struct Jobs {
    pub update_job: update::UpdateJob,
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
