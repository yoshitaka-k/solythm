use crate::{state, config, lang, event, ui};
use crate::ui::setting;
use crate::ui::assets::svg;

/// データの設定を表示する
/// * `ui` - UI
/// * `config` - 設定
/// * `setting_actions` - 設定アクション
/// * `import_mode` - インポート方式
pub(crate) fn view(
    ui: &mut egui::Ui,
    config: &mut config::Config,
    setting_actions: &mut Vec<event::SettingAction>,
    import_mode: &mut state::ImportMode,
) {
    // ヘッダーパネルを表示
    setting::header_panel(ui, svg::FILE_OPEN, lang::current().setting_data.target_summary);

    // 取り込み対象・出力時のタイトルを表示（共通）
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.take_available_width();

        ui.horizontal(|ui| {
            ui.label(format!("{}:", lang::current().setting_data.summary));
            ui.text_edit_singleline(config.summary_mut());
        });

        setting::info_note(ui, config, lang::current().setting_data.summary_note);
    });

    ui.add_space(ui::ADD_SPACING);

    // ヘッダーパネルを表示
    setting::header_panel(ui, svg::FILE_OPEN, lang::current().setting_data.import_mode);

    // インポート方式を表示
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.take_available_width();

        // 方式選択
        ui.horizontal(|ui| {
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
    });

    ui.add_space(ui::ADD_SPACING);

    // インポート/エクスポートボタンを表示
    ui.horizontal(|ui| {
        // インポートボタンを表示
        if ui.button(lang::current().setting_data.import).clicked() {
            let Some(path) = rfd::FileDialog::new()
                .add_filter("ics file", &["ics"])
                .pick_file() else {
                    return;
                };

            // インポート確認モーダルを表示
            setting_actions.push(event::SettingAction::ImportConfirm {
                path: path.to_path_buf(),
                mode: *import_mode,
            });
        }

        // エクスポートボタンを表示
        if ui.button(lang::current().setting_data.export).clicked() {
            let Some(path) = rfd::FileDialog::new()
                .add_filter("ics file", &["ics"])
                .save_file() else {
                    return;
                };

            // エクスポートを実行
            setting_actions.push(event::SettingAction::ExportExecute {
                path: path.to_path_buf(),
            });
        }
    });
}
