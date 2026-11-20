use crate::ui;

/// ボトムメニューバーを描画
/// * `ui` - UI
pub(crate) fn view(
    ui: &mut egui::Ui,
) {
    let style = ui::panel_style(ui, ui::BOTTOM_PANEL_INNER_MARGIN);

    // ボトムメニューバーを作成
    egui::Panel::bottom(ui::BOTTOM_PANEL_NAME).frame(style).show(ui, |ui| {
        egui::Sides::new().shrink_left().truncate().show(ui,
            |ui| {
                ui.label("left");
            },
            |ui| {
                ui.label("right");
            }
        );
    });
}
