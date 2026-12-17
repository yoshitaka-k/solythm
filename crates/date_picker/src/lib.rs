mod svg;
mod date_picker;
pub use date_picker::DatePicker;

/// 日付ピッカーの描画幅
const DRAW_WIDTH: f32 = 270.0;

/// ユニークIDを生成する
const CALENDAR_GRID_ID: &str = "calendar_grid";
const DATE_PICKER_ID: &str = "date_picker";
const DATE_DRAW_ID: &str = "date_draw";

/// 日付ピッカーの表示フォーマット
const DATE_FORMAT: &str = "%Y/%m/%d";

/// ボタンアイコンのサイズ
const PICKER_ICON_SIZE: egui::Vec2 = egui::Vec2::new(
    16.0, // アイコンの幅
    16.0, // アイコンの高さ
);

/// カレンダーアイコンのサイズ
const TOPBAR_ICON_SIZE: egui::Vec2 = egui::Vec2::new(
    14.0, // アイコンの幅
    14.0, // アイコンの高さ
);

/// カレンダーグリッドのスペーシング
const GRID_SPACING: egui::Vec2 = egui::Vec2::new(
    1.0, // 横のスペーシング
    2.0, // 縦のスペーシング
);

/// 日付ボタンのサイズ
const DAY_BUTTON_SIZE: egui::Vec2 = egui::Vec2::new(
    32.0, // ボタンの幅
    16.0, // ボタンの高さ
);

/// 空の日付を表す
const NONE_DAY: i8 = -1;

/// 週の日数
const WEEK_DAYS: usize = 7;

/// 曜日の名前を返す
/// * `return` - 日曜始まりの曜日の名前ベクタ
const WEEK_NAMES: [&str; 7] = [
    "Sun",
    "Mon",
    "Tue",
    "Wed",
    "Thu",
    "Fri",
    "Sat",
];

/// 年の範囲
enum YearRange {
    Min = 2000,
    Max = 2050,
}

/// 月の移動方向
enum MonthDirection {
    Prev = -1,
    Next = 1,
}
