use crate::{state, config, lang, event, ui, solythm};
use crate::ui::setting;
use crate::ui::assets::{self, svg};

/// データの設定を表示する
pub(crate) fn view(
    ui: &mut egui::Ui,
    config: &mut config::Config,
    setting_actions: &mut Vec<event::SettingAction>,
    solythm: &solythm::Solythm,
    remove_all: &mut state::RemoveAllStep,
    import_mode: &mut state::ImportMode,
) {
    // ヘッダーパネルを表示
    setting::header_panel(ui, svg::FILE_OPEN, lang::current().setting_data.import);

    // インポートボタン
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.take_available_width();

        // インポート対象のタイトルを表示
        ui.horizontal(|ui| {
            ui.add_space(if config.language() == "ja" { 12.0 } else { 0.0 });
            ui.label(format!("{}:", lang::current().setting_data.import_summary));
            ui.text_edit_singleline(config.summary_mut());
        });

        ui.add_space(ui::ADD_SPACING);

        // 方式選択
        ui.horizontal(|ui| {
            ui.add_space(if config.language() == "ja" { 0.0 } else { 20.0 });
            ui.label(format!("{}:", lang::current().setting_data.import_mode));
            ui.radio_value(import_mode, state::ImportMode::Append, state::ImportMode::Append.to_string());
            ui.radio_value(import_mode, state::ImportMode::Replace, state::ImportMode::Replace.to_string());
        });

        // 方式についての情報ノートまたは警告ノートを表示
        match *import_mode {
            state::ImportMode::Append => {
                setting::info_note(ui, config, lang::current().setting_data.append_warning);
            }
            state::ImportMode::Replace => {
                setting::warning_note(ui, config, lang::current().setting_data.replace_warning);
            }
        }

        ui.add_space(ui::ADD_SPACING);
        ui.separator();
        ui.add_space(ui::ADD_SPACING);

        // インポートボタンを表示
        if ui.button(lang::current().setting_data.import).clicked()
            && let Some(path) = rfd::FileDialog::new()
                .add_filter("ics file", &["ics"])
                .pick_file()
        {
            setting_actions.push(event::SettingAction::ImportConfirm {
                path: path.to_path_buf(),
                mode: *import_mode,
            });
        }
    });

    ui.add_space(ui::ADD_SPACING);

    // ヘッダーパネルを表示
    setting::header_panel(ui, svg::DATA_TABLE, lang::current().setting_data.data);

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
