mod assets;
mod main;
mod setting;
mod modal;

/// メイン描画関数を公開
pub(crate) use main::view as draw;

use serde::{Deserialize, Serialize};
use crate::lang;
use crate::ui::assets::{color, font, size, svg};

// UI ID

/// トップメニューバーの名前
const TOP_PANEL_NAME: &str = "top_menubar";
/// 下部メニューバーの名前
const BOTTOM_PANEL_NAME: &str = "bottom_menubar";
/// 設定ウィンドウのID
const SETTING_WINDOW_ID: &str = "setting_window";
/// タブパネルの名前
const TAB_PANEL_NAME: &str = "tab_panel";
/// エラーモーダルのID
const ERROR_MODAL_ID: &str = "error_modal";
/// 更新モーダルのID
const UPDATE_MODAL_ID: &str = "update_modal";
/// 履歴画面：詳細のID
const HISTORY_DETAIL_ID: &str = "history_detail";
/// 削除確認モーダルのID
const REMOVE_MODAL_ID: &str = "remove_modal";
/// インポートモーダルのID
const IMPORT_MODAL_ID: &str = "import_modal";

// メインウィンドウの const

/// メインウィンドウの中央のスペーシング
const MAIN_WINDOW_CENTER_SPACING: f32 = 16.0;

/// 『今日で』のサイズ
const MAIN_LYTHM_ASOFDAY_SIZE: f32 = 20.0;
/// 『日数』のサイズ
const MAIN_LYTHM_DAY_SIZE: f32 = 60.0;
/// 『xx 日目』のサイズ
const MAIN_LYTHM_DAYS_SIZE: f32 = 32.0;
/// 日付ピッカーボタンのサイズ
const MAIN_DATE_PICKER_TEXT_SIZE: f32 = 20.0;
/// 日付ピッカーボタンのサイズ
const MAIN_DATE_PICKER_BUTTON_SIZE: egui::Vec2 = egui::Vec2::new(
    158.0, // ボタンの幅
    30.0, // ボタンの高さ
);
/// スコアラベルのサイズ
const MAIN_SCORE_SIZE: f32 = 16.0;
/// リズム保存ボタンのテキストのサイズ
const MAIN_SAVE_TEXT_SIZE: f32 = 18.0;
/// リズム保存ボタンのサイズ
const MAIN_SAVE_BUTTON_SIZE: egui::Vec2 = egui::Vec2::new(
    120.0, // ボタンの幅
    30.0, // ボタンの高さ
);

// 履歴画面の const

/// ユニークIDを生成する
const CALENDAR_GRID_ID: &str = "calendar_grid";

/// 週の日数
const WEEK_DAYS: usize = 7;

/// カレンダーグリッドのスペーシング
const GRID_SPACING: egui::Vec2 = egui::Vec2::new(
    1.0, // 横のスペーシング
    1.0, // 縦のスペーシング
);

/// 日付ボタンのサイズ
const DAY_BUTTON_SIZE: egui::Vec2 = egui::Vec2::new(
    42.5, // ボタンの幅
    20.0, // ボタンの高さ
);

/// 履歴画面：詳細の高さ
const HISTORY_DETAIL_HEIGHT: f32 = 100.0;


// 設定ウィンドウの const

/// 設定ウィンドウの幅
const SETTING_WIDTH: f32 = 380.0;
/// 設定ウィンドウの高さ
const SETTING_HEIGHT: f32 = 260.0;
/// 追加のスペース
const ADD_SPACING: f32 = 4.0;
/// ヘッダーアイコンのスペース
const HEADER_ICON_SPACING: f32 = 4.0;
/// 設定インデントのスペース
const SETTING_INDENT_SPACING: f32 = 10.0;

// モーダルの const

/// モーダルウィンドウの幅
const MODAL_WIDTH: f32 = 300.0;
/// モーダルウィンドウのスペース
const MODAL_SPACING: f32 = 8.0;
/// モーダルラベルの幅
const MODAL_LABEL_WIDTH: f32 = 130.0;

// インポートモーダルの const

/// インポートモーダルの幅
const IMPORT_MODAL_WIDTH: f32 = 260.0;

// 削除確認モーダルの const

/// 削除確認モーダルの幅
const REMOVE_MODAL_WIDTH: f32 = 260.0;

// パネルの内側のマージン

/// トップメニューバーの内側のマージン
const TOP_PANEL_INNER_MARGIN: egui::Margin = egui::Margin {
    left: 10, right: 10, top: 4, bottom: 4,
};
/// 下部メニューバーの内側のマージン
const BOTTOM_PANEL_INNER_MARGIN: egui::Margin = egui::Margin {
    left: 10, right: 10, top: 4, bottom: 6,
};
/// パネルの内側のマージン
const PANEL_INNER_MARGIN: egui::Margin = egui::Margin {
    left: 8, right: 8, top: 0, bottom: 0,
};

/// フォントと SVG ローダーを追加
/// * `ctx` - コンテキスト
pub(crate) fn install(ctx: &egui::Context) {
    font::install(ctx);
    svg::install(ctx);
}

/// テーマ
#[derive(Clone, Copy, PartialEq, Deserialize, Serialize)]
pub(crate) enum Theme {
    Dark,
    Light,
}
impl Theme {
    /// テーマの視覚スタイルを取得
    /// * `return` - テーマの視覚スタイル
    pub(crate) fn visuals(&self) -> egui::Visuals {
        match self {
            Theme::Dark => egui::Visuals::dark(),
            Theme::Light => egui::Visuals::light(),
        }
    }
}
impl std::fmt::Display for Theme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", match self {
            Theme::Dark => lang::current().setting_general.dark.to_string(),
            Theme::Light => lang::current().setting_general.light.to_string(),
        })
    }
}

/// アイコンを追加
/// * `ui` - UI
/// * `icon` - アイコンのパス
/// * `size` - アイコンのサイズ
/// * `color` - アイコンの色
/// * `return` - アイコンのUI
fn add_icon(
    ui: &mut egui::Ui,
    icon: egui::ImageSource<'static>,
    size: f32,
    color: egui::Color32,
) -> egui::Response {
    ui.add(
        egui::Image::new(icon)
            .max_height(size)
            .tint(color)
    )
}

/// ラベルを追加
/// * `ui` - UI
/// * `label` - ラベルのテキスト
/// * `width` - ラベルの幅
/// * `return` - ラベルのレスポンス
fn layout_label(
    ui: &mut egui::Ui,
    label: &str,
    width: f32
) -> egui::Response {
    ui.allocate_ui_with_layout(
        egui::vec2(width, ui.spacing().interact_size.y),
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| {
            ui.set_min_width(width);
            ui.label(label)
        }
    ).inner
}

/// ラベルと同じ色を返す
/// * `ui` - UI
/// * `return` - アイコンの色
fn icon_color(ui: &egui::Ui) -> egui::Color32 {
    ui.visuals().text_color()
}

/// アイコンボタンを作成する
/// * `ui` - UI
/// * `icon` - アイコンのパス
/// * `return` - アイコンボタン
pub(crate) fn icon_button<'a>(
    ui: &mut egui::Ui,
    image: egui::ImageSource<'static>,
) -> egui::Button<'a> {
    let icon = egui::Image::new(image)
        .tint(ui.visuals().text_color())
        .max_size(size::ICON_BUTTON_SIZE);

    egui::Button::new(icon)
}

/// パネルのスタイルを設定
/// * `ui` - UI
/// * `inner_margin` - パネルの内側のマージン
/// * `return` - パネルのスタイル
fn panel_style(ui: &mut egui::Ui, inner_margin: egui::Margin) -> egui::Frame {
    let panel_fill_color = panel_fill_color(ui, false);
    egui::Frame::default()
        .fill(panel_fill_color)
        .inner_margin(inner_margin)
}

/// パネルのスタイルを設定
/// * `ui` - UI
/// * `inner_margin` - パネルの内側のマージン
/// * `return` - パネルのスタイル
fn panel_bar_style(ui: &mut egui::Ui, inner_margin: egui::Margin) -> egui::Frame {
    let panel_fill_color = panel_fill_color(ui, true);
    egui::Frame::default()
        .fill(panel_fill_color)
        .inner_margin(inner_margin)
}

/// パネルの背景色
/// * `ui` - UI
/// * `is_bar` - バーかどうか
/// * `return` - パネルの背景色
fn panel_fill_color(ui: &egui::Ui, is_bar: bool) -> egui::Color32 {
    if ui.ctx().global_style().visuals.dark_mode {
        if is_bar {
            color::DARK_MODE_BAR_COLOR
        } else {
            color::DARK_MODE_PANEL_COLOR
        }
    } else {
        if is_bar {
            color::LIGHT_MODE_BAR_COLOR
        } else {
            color::LIGHT_MODE_PANEL_COLOR
        }
    }
}

/// 曜日の名前を返す
/// * `return` - 日曜始まりの曜日の名前ベクタ
fn week_names() -> [&'static str; WEEK_DAYS] {
    let weeks = &lang::current().main_history;
    [weeks.sun, weeks.mon, weeks.tue, weeks.wed, weeks.thu, weeks.fri, weeks.sat]
}
