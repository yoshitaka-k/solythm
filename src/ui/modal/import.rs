use crate::{state, lang, ui, event, config, solythm};
use crate::ui::modal;
use crate::ui::assets::{self, size, svg};

/// インポートモーダルを表示
///
/// インポートモーダルは以下のステップを持つ:
/// * `Confirm` - インポート確認メッセージを表示
/// * `Completed` - インポート完了メッセージを表示
/// * `NotFound` - インポート対象が見つからないメッセージを表示
/// * `Close` - モーダルを閉じる
///
/// * `ctx` - コンテキスト
/// * `config` - 設定
/// * `solythm` - ソリズム
/// * `import_step` - インポートモーダルのステップ
/// * `setting_actions` - 処理予約されたアクション
pub(crate) fn import(
    ctx: &egui::Context,
    config: &config::Config,
    solythm: &solythm::Solythm,
    import_step: &mut state::ImportStep,
    setting_actions: &mut Vec<event::SettingAction>,
) {
    // モーダルを表示
    let modal = egui::Modal::new(egui::Id::new(ui::IMPORT_MODAL_ID)).show(ctx, |ui| {
        ui.set_width(ui::IMPORT_MODAL_WIDTH);

        // 見出し部分
        ui.horizontal(|ui| {
            ui.add(modal::heading_icon(svg::FILE_OPEN, size::MODAL_ICON_SIZE, ui::icon_color(ui)));
            ui.heading(match import_step {
                state::ImportStep::Confirm { mode: _ } => lang::current().modal_import.confirm_heading,
                state::ImportStep::Completed => lang::current().modal_import.completed_heading,
                state::ImportStep::NotFound => lang::current().modal_import.not_found_heading,
                state::ImportStep::Close => return,
            });
        });

        ui.separator();

        ui.add_space(ui::MODAL_SPACING);

        // インポート確認メッセージを表示
        match import_step {
            state::ImportStep::Confirm { mode } => {
                match mode {
                    state::ImportMode::Append => {
                        ui.label(lang::current().modal_import.append_message
                            .replace("{length}", &solythm.imports_len().to_string()));
                    }
                    state::ImportMode::Replace => {
                        ui.label(lang::current().modal_import.replace_message
                            .replace("{length}", &solythm.imports_len().to_string()));
                    }
                }
            }
            state::ImportStep::Completed => {
                ui.label(lang::current().modal_import.completed_message
                    .replace("{length}", &solythm.imports_len().to_string()));
            }
            state::ImportStep::NotFound => {
                ui.label(lang::current().modal_import.not_found_message);
            }
            state::ImportStep::Close => unreachable!(),
        };

        ui.add_space(ui::MODAL_SPACING);

        // インポートボタンを表示
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let button = match import_step {
                state::ImportStep::Confirm { mode } => {
                    match mode {
                        state::ImportMode::Append => egui::Button::new(lang::current().modal_import.append_button)
                            .fill(assets::import_button_color(config)),
                        state::ImportMode::Replace => egui::Button::new(lang::current().modal_import.replace_button)
                            .fill(assets::remove_button_color(config)),
                    }
                }
                state::ImportStep::Completed => egui::Button::new(lang::current().modal_import.close_button),
                state::ImportStep::NotFound => egui::Button::new(lang::current().modal_import.close_button),
                state::ImportStep::Close => unreachable!(),
            };

            if ui.add(button).clicked() {
                match import_step {
                    state::ImportStep::Confirm { mode } => {
                        setting_actions.push(event::SettingAction::ImportExecute {
                            mode: *mode,
                        });
                    }
                    state::ImportStep::Completed => {
                        *import_step = state::ImportStep::Close;
                    }
                    state::ImportStep::NotFound => {
                        *import_step = state::ImportStep::Close;
                    }
                    state::ImportStep::Close => unreachable!(),
                }
            }
        });
    });

    // モーダルを閉じたらモーダルを非表示にする
    if modal.should_close() {
        *import_step = state::ImportStep::Close;
    }
}
