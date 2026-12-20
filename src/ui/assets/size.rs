use egui::Vec2;

/// アプリアイコンのサイズ
pub(crate) const APP_ICON_SIZE: f32 = 64.0;

// 設定アイコンのサイズ
pub(crate) const SETTINGS_ICON_SIZE: f32 = 14.0;
/// 設定ウィンドウ：トップアイコンのサイズ
pub(crate) const SETTINGS_TOP_ICON_SIZE: f32 = 16.0;

/// モーダルアイコンのサイズ
pub(crate) const MODAL_ICON_SIZE: f32 = 20.0;

/// ボタンアイコンのサイズ
/// * `ICON_BUTTON_SIZE` - ボタンアイコンのサイズ
pub(crate) const ICON_BUTTON_SIZE: Vec2 = Vec2::new(
    24.0,
    18.0,
);

// 履歴画面のサイズ

/// 履歴画面：上部バー：テキストのサイズ
pub(crate) const HISTORY_TOPBAR_TEXT_SIZE: f32 = 16.0;
/// 履歴画面：上部バー：アイコンのサイズ
pub(crate) const HISTORY_TOPBAR_ICON_SIZE: egui::Vec2 = Vec2::new(
    14.0, // アイコンの幅
    14.0, // アイコンの高さ
);
/// 履歴画面：詳細：アイコンのサイズ
pub(crate) const HISTORY_DETAIL_ICON_SIZE: f32 = 14.0;
