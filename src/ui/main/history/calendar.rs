use crate::BASE_COLOR;
use crate::{model, config, solythm, ui};
use crate::ui::assets;

/// カレンダーを表示
/// * `ui` - UI
/// * `date` - 日付
pub(crate) fn view(
    ui: &mut egui::Ui,
    config: &config::Config,
    date: &mut jiff::civil::Date,
    lythms: &Vec<model::Solythm>,
) {
    let days = solythm::make_calendar_days(date.year(), date.month());

    egui::Grid::new(ui::CALENDAR_GRID_ID)
        .num_columns(ui::WEEK_DAYS)
        .spacing(ui::GRID_SPACING)
        .striped(true)
        .show(ui, |ui| {
            for week in ui::week_names().iter() {
                ui.add_sized(ui::DAY_BUTTON_SIZE, egui::Label::new(*week));
            }
            ui.end_row();

            for (index, day) in days.iter().enumerate() {
                let response = day_button_style(ui, &config, day, date, lythms);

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
/// * `return` - 日付ボタンのレスポンス
fn day_button_style(
    ui: &mut egui::Ui,
    config: &config::Config,
    day: &solythm::DayState,
    date: &mut jiff::civil::Date,
    lythms: &Vec<model::Solythm>,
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

    let button = if day.date == *date {
        egui::Button::new(label)
            .fill(BASE_COLOR)
    } else if let Some(_lythm) = lythms.iter().find(|lythm| lythm.reset_date == day.date) {
        egui::Button::new(label)
            .fill(assets::history_day_button_color(config))
    } else {
        egui::Button::new(label)
            .fill(egui::Color32::TRANSPARENT)
    };

    ui.add_sized(ui::DAY_BUTTON_SIZE, button)
}
