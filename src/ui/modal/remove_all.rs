use crate::{state, lang, ui, event, config};
use crate::ui::modal;
use crate::ui::assets::{self, size, svg};

/// 削除確認モーダルを表示
/// * `ctx` - コンテキスト
/// * `config` - 設定
/// * `remove_token` - 削除確認モーダルを表示するためのトークン
/// * `pending_actions` - 処理予約されたアクション
pub(crate) fn remove_all(
    ctx: &egui::Context,
    config: &config::Config,
    remove_all_token: &mut state::RemoveAllToken,
    pending_actions: &mut Vec<event::EventAction>,
) {
    // モーダルを表示
    let modal = egui::Modal::new(egui::Id::new(ui::REMOVE_MODAL_ID)).show(ctx, |ui| {
        ui.set_width(ui::REMOVE_MODAL_WIDTH);

        // 見出し部分
        ui.horizontal(|ui| {
            ui.add(modal::heading_icon(svg::CLEAR_ALL, size::MODAL_ICON_SIZE, egui::Color32::RED));
            ui.heading(lang::current().modal_remove_all.heading);
        });

        ui.separator();

        ui.add_space(ui::MODAL_SPACING);

        // 削除確認メッセージを表示
        ui.label(lang::current().modal_remove_all.message);

        ui.add_space(ui::MODAL_SPACING);

        // 削除ボタンを表示
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let button = egui::Button::new(lang::current().modal_remove_all.button)
                .fill(assets::remove_button_color(config));

            if ui.add(button).clicked() {
                pending_actions.push(event::EventAction::RemoveAll);
                remove_all_token.open = false;
            }
        });
    });

    // モーダルを閉じたらモーダルを非表示にする
    if modal.should_close() {
        remove_all_token.open = false;
    }
}
