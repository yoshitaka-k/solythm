use crate::BASE_COLOR;
use crate::{state, lang, ui, model, solythm, config};
use crate::ui::assets::{self, size, svg};

/// 履歴画面を表示
/// * `ui` - UI
pub(crate) fn view(
    ui: &mut egui::Ui,
    config: &config::Config,
    solythm: &mut solythm::Solythm,
    date: &jiff::civil::Date,
    selected_state: &mut state::SelectedState,
    remove_token: &mut state::RemoveToken,
) {
    let id = ui.make_persistent_id(ui::MAIN_HISTORY_ID);
    *selected_state = ui.data_mut(|data| {
        data.get_temp::<state::SelectedState>(id)
    }).unwrap_or_default();

    if !selected_state.setup {
        selected_state.year = date.year();
        selected_state.month = date.month();
        selected_state.day = date.day();
        selected_state.setup = true;
    }

    // 上部バーを表示
    calendar_topbar_view(ui, id, selected_state);

    // カレンダーを表示
    calendar_view(ui, &config, id, selected_state, solythm.lythms());

    ui.separator();

    // 情報を表示
    detail_view(
        ui,
        config,
        solythm,
        selected_state,
        remove_token,
    );
}

/// 情報を表示
/// * `ui` - UI
/// * `solythm` - ソリズム
/// * `state` - 選択している日付の状態
/// * `remove_token` - 削除確認モーダルを表示するためのトークン
fn detail_view(
    ui: &mut egui::Ui,
    config: &config::Config,
    solythm: &mut solythm::Solythm,
    state: &mut state::SelectedState,
    remove_token: &mut state::RemoveToken,
) {
    let lythms = solythm.lythms().clone();
    let date = jiff::civil::Date::new(state.year, state.month, state.day)
        .expect("Failed to create date");
    let lythm = lythms.iter().find(|lythm| lythm.reset_date == date);
    let Some(lythm) = lythm else {
        return;
    };

    ui.label(format!("Id: {}", lythm.id));
    ui.label(format!("Reset Date: {}", lythm.reset_date.strftime("%Y/%m/%d")));
    ui.label(format!("Score: {}", lythm.score));

    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let button = egui::Button::new(lang::current().main_history.remove)
            .fill(assets::remove_button_color(config));
        if ui.add(button).clicked() {
            remove_token.open = true;
            remove_token.id = Some(lythm.id);
        }
    });
}

/// カレンダーを表示
/// * `ui` - UI
/// * `date` - 日付
fn calendar_view(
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

        let response = ui.add(egui::Button::new(lang::current().main_history.today));
        let today_width = response.rect.width();
        if response.clicked() {
            let today = jiff::Zoned::now().date();
            state.year = today.year();
            state.month = today.month();
            state.day = today.day();
            ui.data_mut(|data| data.insert_temp(id, state.clone()));
        }

        let content_width = 142.0;
        ui.add_space(((available_width - content_width) / 2.0 - today_width).max(0.0));

        let response = ui.add(egui::Button::new(prev_svg))
            .on_hover_text("Previous month");
        if response.clicked() {
            move_month(ui, id, state, -1);
        }

        let label = format!("{:04}/{:02}", state.year, state.month);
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
