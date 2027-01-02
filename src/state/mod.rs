mod token;
mod screen;

pub(crate) use token::ErrorToken;
pub(crate) use token::RemoveToken;
pub(crate) use token::SettingToken;
pub(crate) use screen::MainState;
pub(crate) use screen::RemoveAllStep;
pub(crate) use screen::ImportMode;
pub(crate) use screen::ImportStep;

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

    /// 削除確認モーダルを表示するためのトークン
    pub remove_token: RemoveToken,
    /// 設定ウィンドウを表示するためのデータ
    pub setting_token: SettingToken,
    /// エラーモーダルを表示するためのデータ
    pub error_token: ErrorToken,

    /// メイン画面を管理するためのデータ
    pub main: MainState,

    /// ソリズム管理
    pub solythm: solythm::Solythm,
}

/// ジョブ
pub(crate) struct Jobs {
    pub update_job: update::UpdateJob,
}

/// 設定ウィンドウのタブ
/// * `General` - 一般
/// * `Data` - データ
/// * `Remove` - 削除
/// * `About` - アバウト
#[derive(PartialEq)]
pub(crate) enum SettingTab {
    General,
    Data,
    Remove,
    About,
}
impl std::fmt::Display for SettingTab {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SettingTab::General => write!(f, "{}", lang::current().setting.general),
            SettingTab::Data => write!(f, "{}", lang::current().setting.data),
            SettingTab::Remove => write!(f, "{}", lang::current().setting.remove),
            SettingTab::About => write!(f, "{}", lang::current().setting.about),
        }
    }
}
