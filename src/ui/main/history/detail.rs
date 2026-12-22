use crate::{state, config, solythm, ui};
use crate::ui::assets::{self, size, svg};

/// 情報を表示
/// * `ui` - UI
/// * `solythm` - ソリズム
/// * `date` - 選択している日付
/// * `remove_token` - 削除確認モーダルを表示するためのトークン
pub(crate) fn view(
    ui: &mut egui::Ui,
    config: &config::Config,
    solythm: &mut solythm::Solythm,
    date: &jiff::civil::Date,
    remove_token: &mut state::RemoveToken,
) {
    let lythms = solythm.lythms().clone();
    let days = lythms.iter().filter(|lythm| lythm.reset_date == *date).collect::<Vec<_>>();
    if days.is_empty() { return; }

    // リスト行の高さと行数を取得
    let row_height = ui.text_style_height(&egui::TextStyle::Body)
        .max(size::HISTORY_DETAIL_ICON_SIZE) + 4.0;

    let available_width = ui.available_width();
    let available_height = ui.available_height();

    ui.allocate_ui(egui::vec2(available_width, ui::HISTORY_DETAIL_HEIGHT), |ui| {
        let scroll_area = egui::ScrollArea::vertical()
            .id_salt((ui::HISTORY_DETAIL_ID, date.year(), date.month(), date.day()))
            .auto_shrink([false; 2])
            .max_height(available_height);

        scroll_area.show_rows(
            ui, row_height, days.len(),
            |ui, _raw_range|
        {
            for (index, day) in days.iter().enumerate() {
                let (row_rect, _response) = ui.allocate_exact_size(
                    egui::vec2(available_width, row_height),
                    egui::Sense::click(),
                );

                // 削除ボタン
                let del_icon = egui::Image::new(svg::DELETE)
                    .tint(assets::remove_button_color(config))
                    .max_height(size::HISTORY_DETAIL_ICON_SIZE);
                let del_button = egui::Button::image(del_icon)
                    .fill(egui::Color32::TRANSPARENT);
                let score_icon = egui::Image::new(svg::BEDTIME)
                    .tint(ui.visuals().text_color())
                    .max_height(size::HISTORY_DETAIL_ICON_SIZE);

                // コンテンツの描画
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(row_rect)
                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                |ui| {
                    let spacing = ui.spacing().item_spacing.x;

                    // 番号
                    ui.label(format!("No.{:02}", day.id));

                    // 日付
                    ui.label(format!("{}", day.reset_date.strftime("%Y/%m/%d")));

                    // スコア
                    ui.spacing_mut().item_spacing.x = 1.0;
                    for _ in 0..day.score { ui.add(score_icon.clone()); }
                    ui.spacing_mut().item_spacing.x = spacing;

                    // 右から左に配置
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // スクロールバーとかぶるので、スペースを追加
                        ui.add_space(size::HISTORY_DETAIL_RIGHT_SPACING);

                        // 削除ボタン
                        if ui.add(del_button).clicked() {
                            remove_token.open = true;
                            remove_token.id = Some(day.id);
                        }
                    });
                });

                if index < days.len() - 1 {
                    ui.separator();
                }
            }
        });
    });
}
