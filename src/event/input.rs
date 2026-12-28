use crate::event;

/// Command + Comma キーが押されたら設定ウィンドウを開く
/// * `ui` - ウィジェットのUI
/// * `main_actions` - 処理予約されたアクション
pub(crate) fn command_comma(
    ui: &mut egui::Ui,
    main_actions: &mut Vec<event::MainAction>,
) {
    if ui.input(|input| {
        input.modifiers.matches_exact(egui::Modifiers::COMMAND)
        && input.key_pressed(egui::Key::Comma)
    }) {
        let pos = ui.ctx().input(|input| {
            input.viewport().outer_rect.map(|rect| rect.min)
        });
        main_actions.push(event::MainAction::SettingOpen(pos));
    }
}

/// Command + W キーが押されたら設定ダイアログを閉じる
/// * `ui` - UI
/// * `setting_actions` - 処理予約されたアクション
pub(crate) fn command_w(
    ui: &mut egui::Ui,
    setting_actions: &mut Vec<event::SettingAction>,
) {
    if ui.input(|input| {
        input.modifiers.matches_exact(egui::Modifiers::COMMAND)
        && input.key_pressed(egui::Key::W)
    }) {
        setting_actions.push(event::SettingAction::SettingClose);
    }
}
