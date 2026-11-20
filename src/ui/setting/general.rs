use crate::{config, lang, ui};
use crate::ui::setting;
use crate::ui::assets::svg;

/// 設定の一般設定を表示する
pub(crate) fn view(
    ui: &mut egui::Ui,
    config: &mut config::Config,
) {
    // 言語選択のヘッダーパネルを表示
    setting::header_panel(ui, svg::LANGUAGE, lang::current().setting_general.language);

    // 言語選択のフレームを表示
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.take_available_width();

        ui.horizontal(|ui| {
            for lang in lang::LIST {
                if ui.radio_value(config.language_mut(), lang.code.to_string(), lang.name.to_string()).changed() {
                    lang::set(lang.code);
                }
            }
        });
    });

    ui.add_space(ui::ADD_SPACING);

    // テーマ選択のヘッダーパネルを表示
    setting::header_panel(ui, theme_icon(config), lang::current().setting_general.theme);

    // テーマ選択のフレームを表示
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.take_available_width();

        ui.horizontal(|ui| {
            if ui.radio_value(config.theme_mut(), ui::Theme::Dark, ui::Theme::Dark.to_string()).changed() {
                ui.ctx().set_visuals(ui::Theme::Dark.visuals());
            }
            if ui.radio_value(config.theme_mut(), ui::Theme::Light, ui::Theme::Light.to_string()).changed() {
                ui.ctx().set_visuals(ui::Theme::Light.visuals());
            }
        });
    });
}

/// テーマアイコンを取得
/// * `config` - 設定
fn theme_icon(config: &config::Config) -> egui::ImageSource<'static> {
    if *config.theme() == ui::Theme::Dark {
        svg::DARK_MODE
    } else {
        svg::LIGHT_MODE
    }
}
