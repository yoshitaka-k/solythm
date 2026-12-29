use crate::{state, lang, ui, event, config};
use crate::ui::modal;
use crate::ui::assets::{self, size, svg};

/// 全ての登録日付の削除モーダルを表示
///
/// 削除モーダルは以下のステップを持つ:
/// * `Confirm` - 削除確認メッセージを表示
/// * `Completed` - 削除完了メッセージを表示
/// * `Close` - モーダルを閉じる
///
/// * `ctx` - コンテキスト
/// * `config` - 設定
/// * `remove_step` - 削除モーダルのステップ
/// * `setting_actions` - 処理予約されたアクション
pub(crate) fn remove_all(
    ctx: &egui::Context,
    config: &config::Config,
    remove_step: &mut state::RemoveAllStep,
    setting_actions: &mut Vec<event::SettingAction>,
) {
    // モーダルを表示
    let modal = egui::Modal::new(egui::Id::new(ui::REMOVE_MODAL_ID)).show(ctx, |ui| {
        ui.set_width(ui::REMOVE_MODAL_WIDTH);

        // 見出し部分
        ui.horizontal(|ui| {
            ui.add(modal::heading_icon(svg::CLEAR_ALL, size::MODAL_ICON_SIZE, egui::Color32::RED));
            ui.heading(match remove_step {
                state::RemoveAllStep::Confirm => lang::current().modal_remove_all.confirm_heading,
                state::RemoveAllStep::Completed => lang::current().modal_remove_all.completed_heading,
                state::RemoveAllStep::Close => return,
            });
        });

        ui.separator();

        ui.add_space(ui::MODAL_SPACING);

        // 削除確認メッセージを表示
        match remove_step {
            state::RemoveAllStep::Confirm => {
                ui.label(lang::current().modal_remove_all.confirm_message)
            }
            state::RemoveAllStep::Completed => {
                ui.label(lang::current().modal_remove_all.completed_message)
            }
            state::RemoveAllStep::Close => return,
        };

        ui.add_space(ui::MODAL_SPACING);

        // 削除ボタンを表示
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let button = match remove_step {
                state::RemoveAllStep::Confirm => {
                    let label = egui::RichText::new(lang::current().modal_remove_all.confirm_button)
                        .color(assets::remove_button_text_color(config));
                    egui::Button::new(label)
                        .fill(assets::remove_button_color(config))
                }
                state::RemoveAllStep::Completed => {
                    egui::Button::new(lang::current().modal_remove_all.completed_button)
                }
                state::RemoveAllStep::Close => unreachable!(),
            };

            if ui.add(button).clicked() {
                match remove_step {
                    state::RemoveAllStep::Confirm => {
                        setting_actions.push(event::SettingAction::RemoveAll);
                        *remove_step = state::RemoveAllStep::Completed;
                    }
                    state::RemoveAllStep::Completed => {
                        *remove_step = state::RemoveAllStep::Close;
                    }
                    state::RemoveAllStep::Close => unreachable!(),
                }
            }
        });
    });

    // モーダルを閉じたらモーダルを非表示にする
    if modal.should_close() {
        *remove_step = state::RemoveAllStep::Close;
    }
}
