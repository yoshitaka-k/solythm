use crate::{
    DATE_DRAW_ID, CALENDAR_GRID_ID,
    TOPBAR_ICON_SIZE, TOPBAR_TEXT_SIZE,
    DAY_BUTTON_SIZE, GRID_SPACING,
    WEEK_DAYS, WEEK_NAMES,
    YearRange, MonthDirection,
    svg,
};
use crate::date_picker::{
    PickerState, SelectedState, SelectedResultState, Day,
    last_day_of_month, make_calendar_days,
};

/// カレンダーの状態
pub(crate) struct Calendar<'a> {
    pub date: &'a mut jiff::civil::Date,
    pub button_id: egui::Id,
    pub selected_color: egui::Color32,
}

/// カレンダーを描画する
impl Calendar<'_> {
    /// カレンダーを描画する
    /// * `ui` - ウィジェットのUI
    /// * `return` - 保存状態と閉じ状態
    pub fn draw(&mut self,
        ui: &mut egui::Ui,
    ) -> bool {
        // 日付の状態を保存するIDを生成する
        let id = ui.make_persistent_id(DATE_DRAW_ID);

        // 日付の状態を取得する
        let mut state = ui.data_mut(|data| {
            data.get_temp::<SelectedState>(id)
        }).unwrap_or_default();

        // 日付の状態を初期化する
        if !state.setup {
            state.year = self.date.year();
            state.month = self.date.month();
            state.day = self.date.day();
            state.setup = true;

            // 日付の状態を保存する
            ui.data_mut(|data| data.insert_temp(id, state.clone()));
        }

        // 日付ピッカーの内容を描画する
        let (selected, closed) = self.view(ui, id, &mut state);

        // 日付ピッカーが閉じられた場合、表示状態を更新する
        if closed {
            state.setup = false;
            ui.data_mut(|data| {
                data.insert_temp(id, state.clone());
                data.get_temp_mut_or_default::<PickerState>(self.button_id)
                    .visible = false;
            });
        }

        return selected && closed;
    }

    /// 日付ピッカーを描画する
    /// * `ui` - ウィジェットのUI
    /// * `state` - 選択している日付の状態
    /// * `return` - 保存状態と閉じ状態
    fn view(&mut self,
        ui: &mut egui::Ui,
        id: egui::Id,
        state: &mut SelectedState,
    ) -> (bool, bool) {
        // 選択状態と閉じ状態を初期化する
        let mut result_state = SelectedResultState {
            selected: false,
            closed: false,
        };

        // 上部バーを描画する
        self.topbar_view(ui, id, state);

        ui.separator();

        // カレンダーを描画する
        self.calendar_view(ui, id, state);

        ui.separator();

        // 下部バーを描画する
        self.bottombar_view(ui, state, &mut result_state);

        // 選択状態と閉じ状態を返す
        (result_state.selected, result_state.closed)
    }

    /// カレンダーを描画する
    /// * `ui` - ウィジェットのUI
    /// * `id` - 選択している日付の状態 ID
    /// * `state` - 選択している日付の状態
    fn calendar_view(&mut self,
        ui: &mut egui::Ui,
        id: egui::Id,
        state: &mut SelectedState,
    ) {
        // カレンダーの日付を作成する
        let days = make_calendar_days(state.year, state.month);

        egui::Grid::new(CALENDAR_GRID_ID)
            .num_columns(WEEK_DAYS)
            .spacing(GRID_SPACING)
            .striped(true)
            .show(ui, |ui| {
                for week in WEEK_NAMES.iter() {
                    ui.add_sized(DAY_BUTTON_SIZE, egui::Label::new(*week));
                }
                ui.end_row();

                for (index, day) in days.iter().enumerate() {
                    // 日付ボタンを描画する
                    let response = self.day_button_style(ui, state, day);

                    // 日付ボタンがクリックされた場合、日付を更新する
                    if response.clicked() {
                        state.year = day.date.year();
                        state.month = day.date.month();
                        state.day = day.date.day();
                        ui.data_mut(|data| data.insert_temp(id, state.clone()));
                    }

                    if (index + 1) % WEEK_DAYS == 0 {
                        ui.end_row();
                    }
                }
            });
    }

    /// 上部バーを描画する
    /// * `ui` - ウィジェットのUI
    /// * `id` - 選択している日付の状態 ID
    /// * `state` - 選択している日付の状態
    fn topbar_view(&mut self,
        ui: &mut egui::Ui,
        id: egui::Id,
        state: &mut SelectedState,
    ) {
        let prev_svg = egui::Image::new(svg::ARROW_LEFT)
            .tint(ui.visuals().text_color())
            .max_size(TOPBAR_ICON_SIZE);
        let next_svg = egui::Image::new(svg::ARROW_RIGHT)
            .tint(ui.visuals().text_color())
            .max_size(TOPBAR_ICON_SIZE);

        ui.horizontal(|ui| {
            let available_width = ui.available_width();

            let response = ui.add(egui::Button::new("Today"))
                .on_hover_text("Today");
            let today_width = response.rect.width();
            if response.clicked() {
                let today = jiff::Zoned::now().date();
                state.year = today.year();
                state.month = today.month();
                state.day = today.day();
                ui.data_mut(|data| data.insert_temp(id, state.clone()));
            }

            let content_width = 141.0;
            ui.add_space(((available_width - content_width) / 2.0 - today_width).max(0.0));

            let response = ui.add(egui::Button::new(prev_svg))
                .on_hover_text("Previous month");
            if response.clicked() {
                self.move_month(ui, id, state, MonthDirection::Prev);
            }

            let label = format!("{:04}/{:02}/{:02}", state.year, state.month, state.day);
            ui.label(egui::RichText::new(label).size(TOPBAR_TEXT_SIZE));

            let response = ui.add(egui::Button::new(next_svg))
                .on_hover_text("Next month");
            if response.clicked() {
                self.move_month(ui, id, state, MonthDirection::Next);
            }
        });
    }

    /// 下部バーを描画する
    /// * `ui` - ウィジェットのUI
    /// * `state` - 選択している日付の状態
    /// * `result_state` - 選択状態と閉じ状態
    fn bottombar_view(&mut self,
        ui: &mut egui::Ui,
        state: &mut SelectedState,
        result_state: &mut SelectedResultState,
    ) {
        ui.horizontal(|ui| {
            let available_width = ui.available_width();
            let content_width = 60.0;
            ui.add_space((available_width - content_width).max(0.0));

            // 選択ボタンがクリックされた場合、選択状態を更新する
            if ui.button("Selected").clicked() {
                // 日付を更新する
                *self.date = jiff::civil::Date::new(
                    state.year,
                    state.month,
                    state.day,
                ).expect("Failed to create date");

                result_state.selected = true;
                result_state.closed = true;
            }
        });
    }

    /// 日付が選択されているかどうかを判断する
    /// * `state` - 選択している日付の状態
    /// * `day` - カレンダーの日付
    /// * `return` - 選択されているかどうか
    fn is_selected(&self,
        state: &SelectedState,
        day: &Day,
    ) -> bool {
        state.year == day.date.year()
            && state.month == day.date.month()
            && state.day == day.date.day()
    }

    /// 日付ボタンを描画する
    /// * `ui` - ウィジェットのUI
    /// * `state` - 選択している日付の状態
    /// * `day` - カレンダーの日付
    /// * `return` - 日付ボタンのレスポンス
    fn day_button_style(&self,
        ui: &mut egui::Ui,
        state: &mut SelectedState,
        day: &Day,
    ) -> egui::Response {
        let label = if day.current_month {
            if self.is_selected(state, day) {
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

        let button = if self.is_selected(state, day) {
            egui::Button::new(label)
                .fill(self.selected_color)
        } else {
            egui::Button::new(label)
                .fill(egui::Color32::TRANSPARENT)
        };

        ui.add_sized(DAY_BUTTON_SIZE, button)
    }

    /// 月を移動する
    /// * `state` - 選択している日付の状態
    /// * `month` - 月
    fn move_month(&mut self,
        ui: &mut egui::Ui,
        id: egui::Id,
        state: &mut SelectedState,
        direction: MonthDirection,
    ) {
        // 年が1未満か2050より大きい場合、何もしない
        if state.year < YearRange::Min as i16 || state.year > YearRange::Max as i16 {
            return;
        }

        // 月を移動する
        let month = state.month + direction.offset() as i8;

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
}
