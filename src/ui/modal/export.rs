use crate::{state, lang, ui, solythm};
use crate::ui::modal;
use crate::ui::assets::{size, svg};

/// エクスポートモーダルを表示
///
/// * `ctx` - コンテキスト
/// * `solythm` - ソリズム
/// * `export_step` - エクスポートモーダルのステップ
pub(crate) fn export(
    ctx: &egui::Context,
    solythm: &solythm::Solythm,
    export_step: &mut state::ExportStep,
) {
    // モーダルを表示
    let modal = egui::Modal::new(egui::Id::new(ui::EXPORT_MODAL_ID)).show(ctx, |ui| {
        ui.set_width(ui::EXPORT_MODAL_WIDTH);

        // 見出し部分
        ui.horizontal(|ui| {
            ui.add(modal::heading_icon(svg::FILE_SAVE, size::MODAL_ICON_SIZE, ui::icon_color(ui)));
            ui.heading(lang::current().modal_export.heading);
        });

        ui.separator();

        ui.add_space(ui::MODAL_SPACING);

        // エクスポートメッセージを表示
        ui.label(lang::current().modal_export.message
            .replace("{length}", &solythm.exports_len().to_string()));

        ui.add_space(ui::MODAL_SPACING);

        // 閉じるボタンを表示
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let button = egui::Button::new(lang::current().modal_export.close_button);
            if ui.add(button).clicked() {
                *export_step = state::ExportStep::Close;
            }
        });
    });

    // モーダルを閉じたらモーダルを非表示にする
    if modal.should_close() {
        *export_step = state::ExportStep::Close;
    }
}
