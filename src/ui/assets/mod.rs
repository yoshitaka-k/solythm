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

/// ボタンアイコンの色
/// * `ui` - UI
/// * `return` - ボタンアイコンの色
pub(crate) fn button_icon_color(config: &config::Config) -> egui::Color32 {
    if *config.theme() == ui::Theme::Dark {
        color::DARK_MODE_BUTTON_ICON_COLOR
    } else {
        color::LIGHT_MODE_BUTTON_ICON_COLOR
    }
}

/// タブの選択時の背景色を取得
/// * `ui` - UI
/// * `return` - タブの選択時の背景色
pub(crate) fn tab_selected_color(config: &config::Config) -> egui::Color32 {
    if *config.theme() == ui::Theme::Dark {
        color::DARK_TAB_SELECTED_COLOR
    } else {
        color::LIGHT_TAB_SELECTED_COLOR
    }
}

/// 履歴画面の日付ボタンの背景色を取得
/// * `ui` - UI
/// * `return` - 履歴画面の日付ボタンの背景色
pub(crate) fn history_day_button_color(config: &config::Config) -> egui::Color32 {
    if *config.theme() == ui::Theme::Dark {
        color::DARK_HISTORY_DAY_BUTTON_COLOR
    } else {
        color::LIGHT_HISTORY_DAY_BUTTON_COLOR
    }
}

/// 削除ボタンの色を取得
/// * `ui` - UI
/// * `return` - 削除ボタンの色
pub(crate) fn remove_button_color(config: &config::Config) -> egui::Color32 {
    if *config.theme() == ui::Theme::Dark {
        color::DARK_REMOVE_BUTTON_COLOR
    } else {
        color::LIGHT_REMOVE_BUTTON_COLOR
    }
}
