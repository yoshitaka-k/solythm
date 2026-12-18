use crate::{state, lang, config, event, ui};
use crate::ui::assets;
use crate::ui::assets::{size, svg};

/// トップメニューバーを描画
/// * `ui` - UI
/// * `state` - アプリケーションの状態
/// * `pending_actions` - 待機中のアクション
pub(crate) fn view(
    ui: &mut egui::Ui,
    config: &config::Config,
    pending_actions: &mut Vec<event::EventAction>,
    main_token: &mut state::MainToken,
) {
    let style = ui::panel_style(ui, ui::TOP_PANEL_INNER_MARGIN);
    let button_icon_color = assets::button_icon_color(config);

    // トップメニューバーを作成
    egui::Panel::top(ui::TOP_PANEL_NAME).frame(style).show(ui, |ui| {
        egui::Sides::new().shrink_left().truncate().show(ui,
            |ui| {
                ui.selectable_value(&mut main_token.tab, state::MainTab::Lythm, state::MainTab::Lythm.to_string());
                ui.selectable_value(&mut main_token.tab, state::MainTab::History, state::MainTab::History.to_string());
            },
            |ui| {
                // 設定ボタン
                let hover_text = lang::current().main_top.settings;
                let settings_button_image = egui::Image::new(svg::SETTINGS).tint(button_icon_color);
                if ui.add_sized(size::ICON_BUTTON_SIZE, egui::Button::image(settings_button_image))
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
