mod svg;
mod date_picker;
pub use date_picker::DatePicker;

/// 日付ピッカーの描画幅
const DRAW_WIDTH: f32 = 270.0;

/// ユニークIDを生成する
const CALENDAR_GRID_ID: &str = "calendar_grid";
const DATE_PICKER_ID: &str = "date_picker";
const DATE_DRAW_ID: &str = "date_draw";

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
fn week_names() -> Vec<String> {
    vec![
        "Sun".to_string(),
        "Mon".to_string(),
        "Tue".to_string(),
        "Wed".to_string(),
        "Thu".to_string(),
        "Fri".to_string(),
        "Sat".to_string(),
    ]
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

/// 指定された年月の1日の曜日を返す
///
/// 日曜始まりの曜日に対応する数値を返す
/// 0: 日曜日, 1: 月曜日, 2: 火曜日, 3: 水曜日, 4: 木曜日, 5: 金曜日, 6: 土曜日
///
/// * `year` - 年
/// * `month` - 月
/// * `return` - 曜日に対応する数値
fn first_day_of_week(year: i16, month: i8) -> i8 {
    let date = jiff::civil::Date::new(year, month, 1)
        .expect("Failed to create date");

    match_weekday(date.weekday())
}

/// 指定された年月の最後の日を返す
/// * `year` - 年
/// * `month` - 月
/// * `return` - 最後の日
fn last_day_of_week(year: i16, month: i8) -> i8 {
    let last_day = jiff::civil::Date::new(year, month, 1)
        .expect("Failed to create date")
        .days_in_month();
    let date = jiff::civil::Date::new(year, month, last_day)
        .expect("Failed to create date");

    match_weekday(date.weekday())
}

/// 指定された年月の空白の日数を返す
/// * `year` - 年
/// * `month` - 月
/// * `return` - 空白の日数
fn spacing_days(year: i16, month: i8) -> i8 {
    let first_day_of_week = first_day_of_week(year, month);
    let last_day_of_week = last_day_of_week(year, month);

    // 空白の日数 = 1日の曜日 + 最後の日の曜日 - 6 (週の日数 - 1)
    (first_day_of_week + last_day_of_week - 6).max(0)
}

/// 指定された曜日に対応する数値を返す
/// * `weekday` - 曜日
/// * `return` - 曜日に対応する数値
fn match_weekday(weekday: jiff::civil::Weekday) -> i8 {
    match weekday {
        jiff::civil::Weekday::Sunday => 0,
        jiff::civil::Weekday::Monday => 1,
        jiff::civil::Weekday::Tuesday => 2,
        jiff::civil::Weekday::Wednesday => 3,
        jiff::civil::Weekday::Thursday => 4,
        jiff::civil::Weekday::Friday => 5,
        jiff::civil::Weekday::Saturday => 6,
    }
}
