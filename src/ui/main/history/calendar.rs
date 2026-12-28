use crate::BASE_COLOR;
use crate::{config, lang, solythm, ui};
use crate::ui::assets;

/// カレンダーを表示
/// * `ui` - UI
/// * `date` - 日付
pub(crate) fn view(
    ui: &mut egui::Ui,
    config: &config::Config,
    date: &mut jiff::civil::Date,
    solythm: &solythm::Solythm,
) {
    let days = solythm::make_calendar_days(date.year(), date.month());

    let grid = egui::Grid::new(ui::CALENDAR_GRID_ID)
        .num_columns(ui::WEEK_DAYS)
        .spacing(ui::GRID_SPACING)
        .striped(true);

    grid.show(ui, |ui| {
        for week in lang::week_names().iter() {
            ui.add_sized(
                ui::DAY_BUTTON_SIZE,
                egui::Label::new(*week)
            );
        }
        ui.end_row();

        for (index, day) in days.iter().enumerate() {
            let response = day_button_style(ui, &config, day, date, &solythm);

            // 日付ボタンがクリックされた場合、日付を更新する
            if response.clicked() {
                *date = day.date;
            }

            // 週の終わりに行を終了する
            if (index + 1) % ui::WEEK_DAYS == 0 {
                ui.end_row();
            }
        }
    });
}

/// 日付ボタンのスタイルを設定する
/// * `ui` - UI
/// * `state` - 選択している日付の状態
/// * `day` - 日付
/// * `date` - 選択している日付
/// * `solythm` - リセット日の一覧
/// * `return` - 日付ボタンのレスポンス
fn day_button_style(
    ui: &mut egui::Ui,
    config: &config::Config,
    day: &solythm::DayState,
    date: &mut jiff::civil::Date,
    solythm: &solythm::Solythm,
) -> egui::Response {
    let label = if day.current_month {
        if day.date == *date {
            egui::RichText::new(format!("{}", day.number))
                .color(egui::Color32::WHITE)
        } else {
            egui::RichText::new(format!("{}", day.number))
                .color(ui.visuals().text_color())
        }
    } else {
        egui::RichText::new(format!("{}", day.number))
            .color(ui.visuals().weak_text_color())
    };

    let fill_color = assets::history_day_button_color(config);

    let button = if day.date == *date {
        // 選択された日付の背景色を設定
        if solythm.is_lythm_date(&day.date) {
            // 選択された日付で、リセット日の場合は枠線と背景色を表示
            egui::Button::new(label)
                .stroke(egui::Stroke::new(1.0, BASE_COLOR))
                .fill(fill_color)
        } else {
            // 選択された日付で、リセット日でない場合は枠線だけを表示
            egui::Button::new(label)
                .stroke(egui::Stroke::new(1.0, BASE_COLOR))
                .fill(egui::Color32::TRANSPARENT)
        }
    } else if solythm.is_lythm_date(&day.date) {
        // リセット日の背景色を設定
        if day.current_month {
            // 選択されている年月の背景色を設定
            egui::Button::new(label)
                .fill(fill_color)
        } else {
            // 選択されている年月でない背景色を設定
            egui::Button::new(label)
                .fill(fill_color.lerp_to_gamma(assets::panel_color(config), 0.5))
        }
    } else {
        // それ以外の場合は背景色を透明にする
        egui::Button::new(label)
            .fill(egui::Color32::TRANSPARENT)
    };

    ui.add_sized(ui::DAY_BUTTON_SIZE, button)
}
