use crate::BASE_COLOR;
use crate::{state, model, config, solythm, ui};
use crate::ui::assets;

/// カレンダーを表示
/// * `ui` - UI
/// * `date` - 日付
pub(crate) fn view(
    ui: &mut egui::Ui,
    config: &config::Config,
    id: egui::Id,
    state: &mut state::SelectedState,
    lythms: &Vec<model::Solythm>,
) {
    let days = solythm::make_calendar_days(state.year, state.month);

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
                let response = day_button_style(ui, &config, day, state, lythms);

                // 日付ボタンがクリックされた場合、日付を更新する
                if response.clicked() {
                    state.year = day.date.year();
                    state.month = day.date.month();
                    state.day = day.date.day();
                    ui.data_mut(|data| data.insert_temp(id, state.clone()));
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
    state: &mut state::SelectedState,
    lythms: &Vec<model::Solythm>,
) -> egui::Response {
    let label = if day.current_month {
        egui::RichText::new(format!("{}", day.number))
    } else {
        egui::RichText::new(format!("{}", day.number))
            .color(ui.visuals().weak_text_color())
    };

    let selected_date = jiff::civil::Date::new(state.year, state.month, state.day)
        .expect("Failed to create date");

    let button = if day.date == selected_date {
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
