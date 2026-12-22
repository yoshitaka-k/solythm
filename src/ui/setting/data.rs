use crate::{state,config, lang};
use crate::ui::setting;
use crate::ui::assets::{self, svg};

/// データの設定を表示する
pub(crate) fn view(
    ui: &mut egui::Ui,
    config: &config::Config,
    remove_all_token: &mut state::RemoveAllToken,
) {
    setting::header_panel(ui, svg::DATA_TABLE, lang::current().setting_data.data);

    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.take_available_width();

        ui.horizontal(|ui| {
            ui.add_space(if config.language() == "ja" { 200.0 } else { 220.0 });

            let button = egui::Button::new(lang::current().setting_data.remove_all)
                .fill(assets::remove_button_color(config));

            if ui.add(button).clicked() {
                remove_all_token.open = true;
            }
        });
    });
}
