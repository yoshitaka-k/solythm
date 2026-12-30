use date_picker::DatePicker;
use crate::{BASE_COLOR};
use crate::{state, lang, event, solythm, ui};

/// リズム画面を表示
/// * `ui` - UI
/// * `main_actions` - 処理予約されたアクション
/// * `solythm` - リズム
/// * `main_state` - メイン画面の状態
pub(crate) fn view(
    ui: &mut egui::Ui,
    main_actions: &mut Vec<event::MainAction>,
    solythm: &solythm::Solythm,
    main_state: &mut state::MainState,
) {
    let spacing = ui.style().spacing.clone();
    // 『今日で』を設定
    let lythm_label = egui::RichText::new(lang::current().main_lythm.lythm)
        .size(ui::MAIN_LYTHM_ASOFDAY_SIZE);

    // 『日数』と『日目』を描画するためのレイアウトジョブを作成
    let mut job = egui::text::LayoutJob::default();

    // 『日数』を設定
    let lythm_days = match solythm.lythm_days() {
        Ok(day) => day.to_string(),
        Err(_) => "--".to_string(),
    };
    job.append(&lythm_days, 0.0, egui::TextFormat {
        font_id: egui::FontId::proportional(ui::MAIN_LYTHM_DAY_SIZE),
        color: if lythm_days == "--" {
            ui.visuals().text_color()
        } else {
            BASE_COLOR
        },
        valign: egui::Align::BOTTOM,
        ..Default::default()
    });

    // 『日目』を設定
    job.append(lang::current().main_lythm.days, 4.0, egui::TextFormat {
        font_id: egui::FontId::proportional(ui::MAIN_LYTHM_DAYS_SIZE),
        valign: egui::Align::Center,
        ..Default::default()
    });

    ui.add_space(10.0);

    ui.vertical_centered(|ui| {
        ui.spacing_mut().item_spacing.y = -4.0;

        // 『今日で』を描画
        ui.label(lythm_label);

        // 『日数』と『日目』を描画
        ui.label(job);
    });

    ui.add_space(10.0);
    ui.separator();
    ui.add_space(16.0);

    ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
        // 日付ピッカーを描画する
        // ui.add(DatePicker::new(&mut lythm_state.date));
        ui.add_sized(
            ui::MAIN_DATE_PICKER_BUTTON_SIZE,
            DatePicker::new(&mut main_state.date)
                .selected_color(BASE_COLOR)
                .button_font_size(ui::MAIN_DATE_PICKER_TEXT_SIZE)
                .pupup_position(egui::Pos2::new(14.0, 90.0))
                .language(lang::current().code)
        );

        ui.add_space(8.0);

        // スコアを描画する
        let label = egui::RichText::new(if main_state.score == 0 {
            lang::current().main_lythm.no_score.to_string()
        } else {
            format!("{}: {}", lang::current().main_lythm.score, main_state.score)
        }).size(ui::MAIN_SCORE_SIZE);
        ui.label(label);

        // スコアスライダーを描画する
        ui.add_sized(
            [spacing.slider_width, spacing.slider_rail_height],
            egui::Slider::new(&mut main_state.score, state::SCORE_RANGE).show_value(false)
        );

        ui.add_space(16.0);

        // リズムを保存するボタンを描画する
        let label = egui::RichText::new(lang::current().main_lythm.save)
            .size(ui::MAIN_SAVE_TEXT_SIZE)
            .color(egui::Color32::WHITE);
        let button = egui::Button::new(label)
            .fill(BASE_COLOR);

        if ui.add_sized(ui::MAIN_SAVE_BUTTON_SIZE, button).clicked() {
            main_actions.push(event::MainAction::Now {
                date: main_state.date.to_string(),
                score: main_state.score,
            });
        }
    });
}
