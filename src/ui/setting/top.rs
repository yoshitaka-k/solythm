use crate::{state, config, ui};
use crate::ui::assets;
use crate::ui::assets::{size, svg};

/// 設定ウィンドウの上部パネルを描画
/// * `ui` - UI
pub(crate) fn view(
    ui: &mut egui::Ui,
    config: &config::Config,
    setting_token: &mut state::SettingToken,
) {
    let style = ui::panel_bar_style(ui, ui::TOP_PANEL_INNER_MARGIN);
    let color = ui::icon_color(ui);

    // タブの選択時の背景色を保存
    let selection_bg_fill = ui.style_mut().visuals.selection.bg_fill;

    // タブの選択時の背景色を設定
    ui.style_mut().visuals.selection.bg_fill = assets::tab_selected_color(config);

    egui::Panel::top(ui::TAB_PANEL_NAME).frame(style).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui::add_icon(ui, svg::SETTINGS, size::SETTINGS_TOP_ICON_SIZE, color);

            ui.selectable_value(&mut setting_token.tab, state::SettingTab::General, state::SettingTab::General.to_string());
            ui.selectable_value(&mut setting_token.tab, state::SettingTab::Data, state::SettingTab::Data.to_string());
            ui.selectable_value(&mut setting_token.tab, state::SettingTab::Remove, state::SettingTab::Remove.to_string());
            ui.selectable_value(&mut setting_token.tab, state::SettingTab::About, state::SettingTab::About.to_string());
        });
    });

    // タブの選択時の背景色をリセット
    ui.style_mut().visuals.selection.bg_fill = selection_bg_fill;
}
