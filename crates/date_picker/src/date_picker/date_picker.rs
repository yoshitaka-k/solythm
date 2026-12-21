use crate::{
    DRAW_WIDTH, DATE_FORMAT,
    DATE_PICKER_ID,
    svg,
};
use crate::date_picker::{
    PickerState,
    calendar::Calendar,
};

/// 日付ピッカー
pub struct DatePicker<'a> {
    id: &'a str,
    date: &'a mut jiff::civil::Date,
    selected_color: Option<egui::Color32>,
    button_font_size: Option<f32>,
    pupup_position: Option<egui::Pos2>,
}

impl<'a> DatePicker<'a> {
    /// 日付ピッカーを初期化する
    /// * `return` - 日付ピッカー
    pub fn new(date: &'a mut jiff::civil::Date) -> Self {
        let id = DATE_PICKER_ID;
        Self {
            id,
            date,
            selected_color: None,
            button_font_size: None,
            pupup_position: None,
        }
    }

    /// 選択された日付の色を設定する
    /// * `color` - 選択された日付の色
    /// * `return` - 日付ピッカー
    #[inline]
    pub fn selected_color(mut self, color: egui::Color32) -> Self{
        self.selected_color = Some(color);
        self
    }

    /// ボタンのフォントサイズを設定する
    /// * `font_size` - フォントサイズ
    /// * `return` - 日付ピッカー
    #[inline]
    pub fn button_font_size(mut self, font_size: f32) -> Self {
        self.button_font_size = Some(font_size);
        self
    }

    /// ポップアップの位置を設定する
    /// * `position` - ポップアップの位置
    /// * `return` - 日付ピッカー
    #[inline]
    pub fn pupup_position(mut self, position: egui::Pos2) -> Self {
        self.pupup_position = Some(position);
        self
    }
}

/// 日付ピッカーを描画する
impl egui::Widget for DatePicker<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        // SVG ローダーをインストールする
        egui_extras::install_image_loaders(ui.ctx());

        // 日付ピッカーの状態を保存するIDを生成する
        let id = ui.make_persistent_id(self.id);

        // 日付ピッカーの状態を取得する
        let mut state = ui.data_mut(|data| {
            data.get_temp::<PickerState>(id)
        }).unwrap_or_default();

        // ボタンのラベルとアイコンを生成する
        let font_size = button_font_size(ui, self.button_font_size);
        let label = egui::RichText::new(format!("{}", self.date.strftime(DATE_FORMAT)))
            .size(font_size);
        let icon = egui::Image::new(svg::CALENDAR_TODAY).max_size([font_size, font_size].into());

        // 日付ピッカーの表示ボタンを生成する
        let button = egui::Button::new((icon, label))
            .image_tint_follows_text_color(true);
        let mut response = ui.add(button);

        // ボタンがクリックされた場合、表示状態を更新する
        if response.clicked() {
            state.visible = true;
            ui.data_mut(|data| data.insert_temp(id, state.clone()));
        }

        // 表示状態がtrueの場合、日付ピッカーを描画する
        if state.visible {
            let width = DRAW_WIDTH;
            let pos = self.pupup_position.unwrap_or_else(|| response.rect.left_bottom());

            let egui::InnerResponse {
                inner: selected,
                response: area_response,
            } = egui::Area::new(id)
                .fixed_pos(pos)
                .kind(egui::UiKind::Picker)
                .order(egui::Order::Foreground)
                .show(ui, |ui| {
                    let frame = egui::Frame::popup(ui.style());
                    frame.show(ui, |ui| {
                        ui.set_min_width(width);
                        ui.set_max_width(width);

                        // 日付ピッカーを描画する
                        Calendar{
                            date: self.date,
                            button_id: id,
                            selected_color: selected_color(ui, self.selected_color),
                        }.draw(ui)
                    }).inner
                });

            // 日付が選択された場合、ボタンを変更する
            if selected {
                response.mark_changed();
            }

            // 日付ピッカーが閉じられた場合、表示状態を更新する
            let any_popup_open = ui.any_popup_open();
            if !response.clicked()
                && !any_popup_open
                && area_response.clicked_elsewhere()
            {
                state.visible = false;
                ui.data_mut(|data| data.insert_temp(id, state.clone()));
            }
        }

        response
    }
}

/// 選択された日付の色を取得する
/// * `ui` - UI
/// * `return` - 選択された日付の色
fn selected_color(
    ui: &egui::Ui,
    selected_color: Option<egui::Color32>,
) -> egui::Color32 {
    if let Some(selected_color) = selected_color {
        selected_color
    } else {
        ui.visuals().selection.bg_fill
    }
}

/// ボタンのフォントサイズを取得する
/// * `ui` - UI
/// * `return` - フォントサイズ
fn button_font_size(
    ui: &egui::Ui,
    button_font_size: Option<f32>,
) -> f32 {
    if let Some(font_size) = button_font_size {
        font_size
    } else {
        egui::TextStyle::Button.resolve(ui.style()).size
    }
}
