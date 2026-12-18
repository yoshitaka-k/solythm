use crate::{state, ui, solythm};
use crate::ui::assets::{size, svg};

/// 履歴画面を表示
/// * `ui` - UI
pub(crate) fn view(
    ui: &mut egui::Ui,
    date: &jiff::civil::Date,
    history_token: &mut state::HistoryToken,
) {
    let id = ui.make_persistent_id(ui::MAIN_HISTORY_ID);
    history_token.selected_state = ui.data_mut(|data| {
        data.get_temp::<state::SelectedState>(id)
    }).unwrap_or_default();

    if !history_token.selected_state.setup {
        history_token.selected_state.year = date.year();
        history_token.selected_state.month = date.month();
        history_token.selected_state.day = date.day();
        history_token.selected_state.setup = true;
    }

    // 上部バーを表示
    calendar_topbar_view(ui, id, &mut history_token.selected_state);

    // カレンダーを表示
    calendar_view(ui, &history_token.selected_state);

    ui.separator();
}

/// カレンダーを表示
/// * `ui` - UI
/// * `date` - 日付
fn calendar_view(
    ui: &mut egui::Ui,
    state: &state::SelectedState,
) {
    let days = solythm::make_calendar_days(state.year, state.month);

    egui::Grid::new(ui::CALENDAR_GRID_ID)
        .num_columns(ui::WEEK_DAYS)
        .spacing(ui::GRID_SPACING)
        .striped(true)
        .show(ui, |ui| {
            for week in ui::WEEK_NAMES.iter() {
                ui.add_sized(ui::DAY_BUTTON_SIZE, egui::Label::new(*week));
            }
            ui.end_row();

            for (index, day) in days.iter().enumerate() {
                let label = if day.current_month {
                    egui::RichText::new(format!("{}", day.number))
                } else {
                    egui::RichText::new(format!("{}", day.number))
                        .color(ui.visuals().weak_text_color())
                };

                let button = egui::Button::new(label)
                    .fill(egui::Color32::TRANSPARENT);

                ui.add_sized(ui::DAY_BUTTON_SIZE, button);

                // 週の終わりに行を終了する
                if (index + 1) % ui::WEEK_DAYS == 0 {
                    ui.end_row();
                }
            }
        });
}

/// 上部バーを描画する
/// * `ui` - ウィジェットのUI
/// * `id` - 選択している日付の状態 ID
/// * `state` - 選択している日付の状態
fn calendar_topbar_view(
    ui: &mut egui::Ui,
    id: egui::Id,
    state: &mut state::SelectedState,
) {
    let prev_svg = egui::Image::new(svg::KEYBOARD_ARROW_LEFT).max_size(size::HISTORY_TOPBAR_ICON_SIZE);
    let next_svg = egui::Image::new(svg::KEYBOARD_ARROW_RIGHT).max_size(size::HISTORY_TOPBAR_ICON_SIZE);

    ui.horizontal(|ui| {
        let available_width = ui.available_width();
        let content_width = 130.0;
        ui.add_space(((available_width - content_width) / 2.0).max(0.0));

        let response = ui.add(egui::Button::new(prev_svg))
            .on_hover_text("Previous month");
        if response.clicked() {
            move_month(ui, id, state, -1);
        }

        let label = format!("{}/{}/{}", state.year, state.month, state.day);
        ui.label(egui::RichText::new(label).size(size::HISTORY_TOPBAR_TEXT_SIZE));

        let response = ui.add(egui::Button::new(next_svg))
            .on_hover_text("Next month");
        if response.clicked() {
            move_month(ui, id, state, 1);
        }
    });
}

/// 月を移動する
/// * `state` - 選択している日付の状態
/// * `month` - 月
fn move_month(
    ui: &mut egui::Ui,
    id: egui::Id,
    state: &mut state::SelectedState,
    direction: i8,
) {
    // 年が1未満か2050より大きい場合、何もしない
    if state.year < 2020 as i16 || state.year > 2050 as i16 {
        return;
    }

    // 月を移動する
    let month = state.month + direction as i8;

    // 月が1未満の場合、年を1減らして月を12にする
    if month < 1 {
        state.year -= 1;
        state.month = 12;

    // 月が12より大きい場合、年を1増やして月を1にする
    } else if month > 12 {
        state.year += 1;
        state.month = 1;

    // 月が1から12の場合、月を更新する
    } else {
        state.month = month;
    }

    // 日付が月の最後の日を超えている場合、日付を月の最後の日にする
    if state.day > last_day_of_month(state.year, state.month) {
        state.day = last_day_of_month(state.year, state.month);
    }

    // 日付の状態を保存する
    ui.data_mut(|data| data.insert_temp(id, state.clone()));
}

/// 月の最後の日を取得する
/// * `year` - 年
/// * `month` - 月
/// * `return` - 月の最後の日
fn last_day_of_month(year: i16, month: i8) -> i8 {
    jiff::civil::Date::new(year, month, 1)
        .expect("Failed to create date")
        .days_in_month()
}
