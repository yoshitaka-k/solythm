mod view;
mod top;
mod general;
mod data;
mod remove;
mod about;

pub(crate) use view::view;

use crate::{config, lang, event, ui};
use crate::ui::assets::{self, size, svg};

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

/// 情報ノートを表示
/// * `ui` - UI
/// * `config` - 設定
/// * `text` - 情報ノートのテキスト
fn info_note(
    ui: &mut egui::Ui,
    config: &config::Config,
    text: &str
) {
    // 情報ノートを表示
    icon_note(
        ui,
        (
            svg::INFO,
            size::INFO_ICON_SIZE,
            assets::info_color(config),
        ),
        text,
    );
}

/// 警告ノートを表示
/// * `ui` - UI
/// * `config` - 設定
/// * `text` - 警告ノートのテキスト
fn warning_note(
    ui: &mut egui::Ui,
    config: &config::Config,
    text: &str
) {
    // 警告ノートを表示
    icon_note(
        ui,
        (
            svg::WARNING,
            size::WARNING_ICON_SIZE,
            assets::warning_color(config),
        ),
        text,
    );
}

/// アイコンノートを表示
/// * `ui` - UI
/// * `icon_style` - アイコン（アイコン、サイズ、色スタイル）
/// * `text` - テキスト
fn icon_note(
    ui: &mut egui::Ui,
    icon_style: (egui::ImageSource<'static>, f32, egui::Color32),
    text: &str
) {
    // デフォルトのスペースの幅を避けておく
    let spacing = ui.spacing().item_spacing.x;

    // アイコン、サイズ、色スタイルを取得
    let (icon, size, color) = icon_style;

    // アイコンとテキストを表示
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.add(egui::Image::new(icon).max_height(size).tint(color));
        ui.spacing_mut().item_spacing.x = spacing;
        ui.add(egui::Label::new(
            egui::RichText::new(text).weak(),
        ));
    });
}
