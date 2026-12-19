use crate::{state, lang, ui, event, config};
use crate::ui::modal;
use crate::ui::assets::{self, size, svg};

/// 削除確認モーダルを表示
/// * `ctx` - コンテキスト
/// * `config` - 設定
/// * `remove_token` - 削除確認モーダルを表示するためのトークン
/// * `pending_actions` - 処理予約されたアクション
pub(crate) fn remove(
    ctx: &egui::Context,
    config: &config::Config,
    remove_token: &mut state::RemoveToken,
    pending_actions: &mut Vec<event::EventAction>,
) {
    let Some(record_id) = remove_token.id else {
        return;
    };

    // モーダルを表示
    let modal = egui::Modal::new(egui::Id::new(ui::REMOVE_MODAL_ID)).show(ctx, |ui| {
        ui.set_width(ui::REMOVE_MODAL_WIDTH);

        // 見出し部分
        ui.horizontal(|ui| {
            ui.add(modal::heading_icon(svg::REMOVE, size::MODAL_ICON_SIZE, egui::Color32::RED));
            ui.heading(lang::current().modal_remove.heading);
        });

        ui.separator();

        ui.add_space(ui::MODAL_SPACING);

        // 削除確認メッセージを表示
        ui.label(lang::current().modal_remove.message);

        ui.add_space(ui::MODAL_SPACING);

        // 削除ボタンを表示
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let button = egui::Button::new(lang::current().modal_remove.button)
                .fill(assets::remove_button_color(config));

            if ui.add(button).clicked() {
                pending_actions.push(event::EventAction::RemoveRecord(record_id));
                remove_token.open = false;
                remove_token.id = None;
            }
        });
    });

    // モーダルを閉じたらモーダルを非表示にする
    if modal.should_close() {
        remove_token.open = false;
        remove_token.id = None;
    }
}
