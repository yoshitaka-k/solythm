use getset::{Getters, MutGetters};
use serde::{Deserialize, Serialize};

use crate::ui;

/// アプリケーションを管理する構造体
#[derive(Clone, Getters, MutGetters)]
#[derive(Serialize, Deserialize)]
#[getset(get = "pub", get_mut = "pub")]
#[serde(default)]
pub struct Config {
    /// 言語
    language: String,

    /// テーマ
    theme: ui::Theme,
}

/// Config のデフォルト値
impl Default for Config {
    fn default() -> Self {
        Self {
            language: "en".to_string(),
            theme: ui::Theme::Dark,
        }
    }
}

impl Config {
    /// 新しい Config を作成
    /// * `return` - Config のインスタンス
    pub fn new() -> Self {
        Self::default()
    }
}
