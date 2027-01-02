use crate::{state, config, lang, solythm};
use crate::ui::setting;
use crate::ui::assets::{self, svg};

/// 削除の設定を表示する
/// * `ui` - UI
/// * `config` - 設定
/// * `solythm` - ソリズム
/// * `remove_all` - 削除ステップ
pub(crate) fn view(
    ui: &mut egui::Ui,
    config: &mut config::Config,
    solythm: &solythm::Solythm,
    remove_all: &mut state::RemoveAllStep,
) {
    // ヘッダーパネルを表示
    setting::header_panel(ui, svg::DATA_TABLE, lang::current().setting_data.data_remove);

    // データ削除ボタン
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.take_available_width();

        ui.horizontal(|ui| {
            ui.add_space(if config.language() == "ja" { 200.0 } else { 220.0 });

            let label = egui::RichText::new(lang::current().setting_data.remove_all)
                .color(assets::remove_button_text_color(config));
            let button = egui::Button::new(label)
                .fill(assets::remove_button_color(config));

            if ui.add_enabled(solythm.len() > 0, button)
                .on_disabled_hover_text(lang::current().setting_data.remove_all_disabled)
                .clicked()
            {
                *remove_all = state::RemoveAllStep::Confirm;
            }
        });
    });
}
