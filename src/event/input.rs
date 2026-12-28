use crate::event;

/// Command + Comma キーが押されたら設定ウィンドウを開く
/// * `ui` - ウィジェットのUI
/// * `pending_actions` - 処理予約
pub(crate) fn command_comma(
    ui: &mut egui::Ui,
    pending_actions: &mut Vec<event::MainAction>,
) {
    if ui.input(|input| {
        input.modifiers.matches_exact(egui::Modifiers::COMMAND)
        && input.key_pressed(egui::Key::Comma)
    }) {
        let pos = ui.ctx().input(|input| {
            input.viewport().outer_rect.map(|rect| rect.min)
        });
        pending_actions.push(event::MainAction::SettingOpen(pos));
    }
}

/// Command + W キーが押されたら設定ダイアログを閉じる
/// * `ui` - UI
/// * `pending_actions` - 処理予約
pub(crate) fn command_w(
    ui: &mut egui::Ui,
    pending_actions: &mut Vec<event::SettingAction>,
) {
    if ui.input(|input| {
        input.modifiers.matches_exact(egui::Modifiers::COMMAND)
        && input.key_pressed(egui::Key::W)
    }) {
        pending_actions.push(event::SettingAction::SettingClose);
    }
}
