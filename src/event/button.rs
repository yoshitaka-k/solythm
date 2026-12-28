use crate::state;

/// 設定ダイアログを開く
/// * `setting_token` - 設定ウィンドウトークン
/// * `pos` - 設定ウィンドウの表示位置
pub(crate) fn setting_open(
    setting_token: &mut state::SettingToken,
    pos: Option<egui::Pos2>,
) {
    // タブを初期化
    setting_token.tab = state::SettingTab::General;
    // インポート方式を初期化
    setting_token.import_mode = state::ImportMode::Append;

    // 設定ウィンドウの表示位置を設定
    setting_token.pos = pos;

    // 設定ウィンドウを開く
    setting_token.open = true;
}
