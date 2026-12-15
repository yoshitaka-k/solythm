#![warn(clippy::all, rust_2018_idioms)]

mod config;
mod state;
mod lang;
mod render;
mod ui;
mod event;
mod update;
mod error;
mod model;
mod solythm;

pub use config::Config;
pub use render::Render;

/// アプリケーション名
pub const APP_NAME: &str = "Solythm";

/// GitHub リポジトリ URL
pub(crate) const GITHUB_URL: &str = "https://github.com/{repository}";

/// アップデート確認リクエスト URL
pub(crate) const REQUEST_URL: &str = "https://api.github.com/repos/{repository}/releases/latest";
