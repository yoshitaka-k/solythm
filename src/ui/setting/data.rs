use crate::{state, config, lang, event, ui, solythm};
use crate::ui::setting;
use crate::ui::assets::{self, svg};

/// データの設定を表示する
pub(crate) fn view(
    ui: &mut egui::Ui,
    config: &config::Config,
    pending_actions: &mut Vec<event::EventAction>,
    solythm: &solythm::Solythm,
    remove_all_step: &mut state::RemoveAllStep,
) {
    // ヘッダーパネルを表示
    setting::header_panel(ui, svg::FILE_OPEN, lang::current().setting_data.import);

    // インポートボタン
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.take_available_width();

        // インポートボタンを表示
        ui.horizontal(|ui| {
            // インポートボタンを表示
            if ui.button(lang::current().setting_data.import).clicked()
                && let Some(path) = rfd::FileDialog::new()
                    .add_filter("ics file", &["ics"])
                    .pick_file()
            {
                pending_actions.push(event::EventAction::Import(path.to_path_buf()));
            }
        });
    });

    ui.add_space(ui::ADD_SPACING);

    // ヘッダーパネルを表示
    setting::header_panel(ui, svg::DATA_TABLE, lang::current().setting_data.data);

    // データ削除ボタン
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.take_available_width();

        ui.horizontal(|ui| {
            ui.add_space(if config.language() == "ja" { 200.0 } else { 220.0 });

            let button = egui::Button::new(lang::current().setting_data.remove_all)
                .fill(assets::remove_button_color(config));

            if ui.add_enabled(solythm.len() > 0, button)
                .on_disabled_hover_text(lang::current().setting_data.remove_all_disabled)
                .clicked()
            {
                *remove_all_step = state::RemoveAllStep::Confirm;
            }
        });
    });
}
