use crate::{state, lang, event, ui, APP_NAME};
use crate::event::input;
use crate::ui::{setting, modal};

/// 設定ウィンドウを描画
/// * `ctx` - コンテキスト
pub(crate) fn view(
    ctx: &egui::Context,
    state: &mut state::State,
    setting_actions: &mut Vec<event::SettingAction>,
) {
    let window_id = egui::ViewportId::from_hash_of(ui::SETTING_WINDOW_ID);

    // 設定ウィンドウのオプションを設定
    let mut options = egui::ViewportBuilder::default()
        .with_title(format!("{} - {}", APP_NAME, lang::current().setting.heading))
        .with_inner_size([ui::SETTING_WIDTH, ui::SETTING_HEIGHT])
        .with_maximize_button(false)
        .with_resizable(false);

    // ウィンドウの表示位置を指定
    // take()で、取り出して None にする（ボタン押下時だけ位置更新と前面化）
    if let Some(pos) = state.setting_token.pos.take() {
        // ウィンドウの位置を指定
        options = options.with_position(pos);

        // 表示していたら、ウィンドウの位置を更新して前面に出す
        ctx.send_viewport_cmd_to(window_id, egui::ViewportCommand::OuterPosition(pos));
        ctx.send_viewport_cmd_to(window_id, egui::ViewportCommand::Focus);
    }

    // 設定ウィンドウを表示
    ctx.show_viewport_immediate(window_id, options, |ui, _class| {
        // 設定ウィンドウの上部パネルを描画
        setting::top::view(ui, &state.config, &mut state.setting_token);

        let style = ui::panel_style(ui, ui::TOP_PANEL_INNER_MARGIN);

        // 設定ウィンドウの中央パネルを描画
        egui::CentralPanel::default().frame(style).show(ui, |ui| {
            match state.setting_token.tab {
                state::SettingTab::General => {
                    setting::general::view(ui, &mut state.config)
                }
                state::SettingTab::Data => {
                    setting::data::view(ui,
                        &mut state.config,
                        setting_actions,
                        &mut state.setting_token.import_mode,
                    )
                }
                state::SettingTab::Remove => {
                    setting::remove::view(ui,
                        &mut state.config,
                        &state.solythm,
                        &mut state.setting_token.remove_step,
                    )
                }
                state::SettingTab::About => {
                    setting::about::view(ui, setting_actions)
                }
            }
        });

        // Command + W キーが押されたら閉じる
        input::command_w(ui, setting_actions);

        // ウィンドウの閉じるボタンが押されたら閉じる
        if ui.input(|input| input.viewport().close_requested()) {
            setting_actions.push(event::SettingAction::SettingClose);
        }

        // インポートモーダルを表示
        if matches!(
            state.setting_token.import_step,
            state::ImportStep::Confirm { mode: _ }
            | state::ImportStep::Completed
            | state::ImportStep::NotFound
        ) {
            modal::import(
                ctx,
                &state.config,
                &state.solythm,
                &mut state.setting_token.import_step,
                setting_actions,
            );
        }

        // エクスポートモーダルを表示
        if matches!(
            state.setting_token.export_step,
            state::ExportStep::Completed
        ) {
            modal::export(
                ctx,
                &state.solythm,
                &mut state.setting_token.export_step,
            );
        }

        // すべての登録日付を削除モーダルを表示
        if matches!(
            state.setting_token.remove_step,
            state::RemoveAllStep::Confirm | state::RemoveAllStep::Completed
        ) {
            modal::remove_all(
                ctx,
                &state.config,
                &mut state.setting_token.remove_step,
                setting_actions,
            );
        }

        // エラーメッセージを描画
        if state.setting_token.error.open {
            modal::error(
                ui.ctx(),
                &mut state.setting_token.error,
            );
        }

        // 更新モーダルを表示
        if state.setting_token.update.open {
            modal::update(ui, &mut state.setting_token.update);
        }
    });
}
