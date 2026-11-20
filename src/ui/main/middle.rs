/// 中央パネルを表示
/// * `ui` - UI
/// * `config` - 設定
pub(crate) fn view(
    ui: &mut egui::Ui,
) {
    egui::CentralPanel::default().show(ui, |ui| {
        ui.label("Hello, world!");
    });
}
