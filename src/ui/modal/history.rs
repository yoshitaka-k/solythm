use crate::{state, lang, ui, event, config};
use crate::ui::modal;
use crate::ui::assets::{self, size, svg};

/// 削除確認モーダルを表示
/// * `ctx` - コンテキスト
/// * `config` - 設定
/// * `remove_token` - 削除確認モーダルを表示するためのトークン
/// * `main_actions` - 処理予約されたアクション
pub(crate) fn remove(
    ctx: &egui::Context,
    config: &config::Config,
    remove_token: &mut state::RemoveToken,
    main_actions: &mut Vec<event::MainAction>,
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
            let label = egui::RichText::new(lang::current().modal_remove.button)
                .color(assets::remove_button_text_color(config));
            let button = egui::Button::new(label)
                .fill(assets::remove_button_color(config));

            if ui.add(button).clicked() {
                main_actions.push(event::MainAction::RemoveRecord(record_id));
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
