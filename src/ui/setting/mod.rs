mod view;
mod top;
mod general;
mod data;
mod about;

pub(crate) use view::view;

use crate::{lang, event, ui};
use crate::ui::assets::size;

/// ヘッダーパネルを表示
/// * `ui` - UI
/// * `icon` - アイコン
/// * `label` - ラベル
/// * `update_job` - アップデート確認ボタン
fn header_panel(
    ui: &mut egui::Ui,
    icon: egui::ImageSource<'static>,
    label: &str,
) {
    let spacing = ui.spacing().item_spacing.x;

    // ボタンの色を設定
    let icon_color = ui::icon_color(ui);

    ui.horizontal(|ui| {
        ui.add_space(ui::SETTING_INDENT_SPACING);
        ui.spacing_mut().item_spacing.x = ui::HEADER_ICON_SPACING;
        ui.add(egui::Image::new(icon).max_height(size::SETTINGS_ICON_SIZE).tint(icon_color));
        ui.spacing_mut().item_spacing.x = spacing;
        ui.label(label);
    });
}

/// アプリ情報のヘッダーパネルを表示
/// * `ui` - UI
/// * `icon` - アイコン
/// * `label` - ラベル
/// * `setting_actions` - 処理予約されたアクション
fn about_header_panel(
    ui: &mut egui::Ui,
    icon: egui::ImageSource<'static>,
    label: &str,
    setting_actions: &mut Vec<event::SettingAction>,
) {
    ui.horizontal(|ui| {
        header_panel(ui, icon, label);

        // アップデート確認ボタン
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(lang::current().setting_about.check_for_updates).clicked() {
                setting_actions.push(event::SettingAction::CheckForUpdate);
            }
        });
    });
}
