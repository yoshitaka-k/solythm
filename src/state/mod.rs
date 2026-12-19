mod token;

pub(crate) use token::ErrorToken;
pub(crate) use token::MainToken;
pub(crate) use token::LythmToken;
pub(crate) use token::HistoryToken;
pub(crate) use token::RemoveToken;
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
    /// 設定
    pub config: config::Config,
    /// メイン画面でのタブ選択を管理するトークン
    pub main_token: MainToken,
    /// メイン画面で日付と指数を管理するためのデータ
    pub lythm_token: LythmToken,
    /// 履歴画面で選択日付を管理するためのデータ
    pub history_token: HistoryToken,
    /// 削除確認モーダルを表示するためのトークン
    pub remove_token: RemoveToken,
    /// 設定ウィンドウを表示するためのデータ
    pub setting_token: SettingToken,
    /// 更新モーダルを表示するためのデータ
    pub update_token: update::UpdateToken,
    /// エラーモーダルを表示するためのデータ
    pub error_token: ErrorToken,
    /// ソリズム管理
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
#[derive(Debug,Clone, Default)]
pub(crate) struct SelectedState {
    pub year: i16,
    pub month: i8,
    pub day: i8,
    pub setup: bool,
}
