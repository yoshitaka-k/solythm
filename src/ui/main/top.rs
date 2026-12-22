use crate::{lang, event, ui};
use crate::ui::assets::{size, svg};

/// トップメニューバーを描画
/// * `ui` - UI
/// * `state` - アプリケーションの状態
/// * `pending_actions` - 待機中のアクション
pub(crate) fn view(
    ui: &mut egui::Ui,
    pending_actions: &mut Vec<event::EventAction>,
) {
    let style = ui::panel_bar_style(ui, ui::TOP_PANEL_INNER_MARGIN);

    // トップメニューバーを作成
    egui::Panel::top(ui::TOP_PANEL_NAME).frame(style).show(ui, |ui| {
        egui::Sides::new().shrink_left().truncate().show(ui,
            |_ui| {
                // 何もしない
            },
            |ui| {
                // 設定ボタン
                let hover_text = lang::current().main_top.settings;
                let button = ui::icon_button(ui, svg::SETTINGS);

                // 設定ボタンを描画
                if ui.add_sized(size::ICON_BUTTON_SIZE, button)
                    .on_hover_text(hover_text).clicked()
                {
                    let pos = ui.ctx().input(|input| {
                        input.viewport().outer_rect.map(|rect| rect.min)
                    });
                    pending_actions.push(event::EventAction::SettingOpen(pos));
                }
            },
        );
    });
}
