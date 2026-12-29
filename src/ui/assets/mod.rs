pub(crate) mod color;
pub(crate) mod size;
pub(crate) mod font;
pub(crate) mod svg;

use crate::{config, ui};

/// アプリアイコン
pub(crate) const APP_ICON: egui::ImageSource<'static> = svg::bytes_source(
    "bytes://assets/icon.png",
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/icon.png")),
);

/// タブの選択時の背景色を取得
/// * `config` - 設定
/// * `return` - タブの選択時の背景色
pub(crate) fn tab_selected_color(config: &config::Config) -> egui::Color32 {
    if *config.theme() == ui::Theme::Dark {
        color::DARK_TAB_SELECTED_COLOR
    } else {
        color::LIGHT_TAB_SELECTED_COLOR
    }
}

/// パネルの背景色を取得
/// * `config` - 設定
/// * `return` - パネルの背景色
pub(crate) fn panel_color(config: &config::Config) -> egui::Color32 {
    if *config.theme() == ui::Theme::Dark {
        color::DARK_MODE_PANEL_COLOR
    } else {
        color::LIGHT_MODE_PANEL_COLOR
    }
}

/// 日付ボタンの背景色を取得
/// * `config` - 設定
/// * `return` - 日付ボタンの背景色
pub(crate) fn day_button_text_color(config: &config::Config) -> egui::Color32 {
    if *config.theme() == ui::Theme::Dark {
        color::DARK_DAY_BUTTON_TEXT_COLOR
    } else {
        color::LIGHT_DAY_BUTTON_TEXT_COLOR
    }
}

/// 履歴画面の日付ボタンの背景色を取得
/// * `config` - 設定
/// * `return` - 履歴画面の日付ボタンの背景色
pub(crate) fn day_button_fill_color(config: &config::Config) -> egui::Color32 {
    if *config.theme() == ui::Theme::Dark {
        color::DARK_DAY_BUTTON_FILL_COLOR
    } else {
        color::LIGHT_DAY_BUTTON_FILL_COLOR
    }
}

pub(crate) fn day_button_stroke_color(config: &config::Config) -> egui::Color32 {
    if *config.theme() == ui::Theme::Dark {
        color::DARK_DAY_BUTTON_STROKE_COLOR
    } else {
        color::LIGHT_DAY_BUTTON_STROKE_COLOR
    }
}

/// インポートボタンの色を取得
/// * `config` - 設定
/// * `return` - インポートボタンの色
pub(crate) fn import_button_color(config: &config::Config) -> egui::Color32 {
    if *config.theme() == ui::Theme::Dark {
        color::DARK_IMPORT_BUTTON_COLOR
    } else {
        color::LIGHT_IMPORT_BUTTON_COLOR
    }
}

/// ボタンのテキストの色を取得
/// * `config` - 設定
/// * `return` - ボタンのテキストの色
pub(crate) fn remove_button_text_color(config: &config::Config) -> egui::Color32 {
    if *config.theme() == ui::Theme::Dark {
        color::DARK_REMOVE_BUTTON_TEXT_COLOR
    } else {
        color::LIGHT_REMOVE_BUTTON_TEXT_COLOR
    }
}

/// 削除ボタンの色を取得
/// * `config` - 設定
/// * `return` - 削除ボタンの色
pub(crate) fn remove_button_color(config: &config::Config) -> egui::Color32 {
    if *config.theme() == ui::Theme::Dark {
        color::DARK_REMOVE_BUTTON_COLOR
    } else {
        color::LIGHT_REMOVE_BUTTON_COLOR
    }
}

/// 情報アイコンの色
/// * `config` - 設定
/// * `return` - 情報アイコンの色
pub(crate) fn info_color(config: &config::Config) -> egui::Color32 {
    if *config.theme() == ui::Theme::Dark {
        color::DARK_INFO_COLOR
    } else {
        color::LIGHT_INFO_COLOR
    }
}

/// 警告アイコンの色
/// * `config` - 設定
/// * `return` - 警告アイコンの色
pub(crate) fn warning_color(config: &config::Config) -> egui::Color32 {
    if *config.theme() == ui::Theme::Dark {
        color::DARK_WARNING_COLOR
    } else {
        color::LIGHT_WARNING_COLOR
    }
}
