mod solythm;
pub(crate) use solythm::Solythm;

/// カレンダーの最大日数
///
/// 週によって高さがブレるので、6週分の日数
const MAX_CALENDAR_DAYS: i8 = 42;

/// 日付の状態
#[derive(Debug)]
pub(crate) struct DayState {
    pub number: i8,
    pub current_month: bool,
    pub date: jiff::civil::Date,
}

/// カレンダーの日付を作成する
/// * `year` - 年
/// * `month` - 月
/// * `return` - カレンダーの日付
pub(crate) fn make_calendar_days(
    year: i16,
    month: i8,
) -> Vec<DayState> {
    let first_day = jiff::civil::Date::new(year, month, 1)
        .expect("Failed to create date");

    // カレンダーの最初の日を取得する
    // 当月の最初の日が日曜日でない場合は、前月の日を取得する
    let mut start_day = first_day;
    while start_day.weekday() != jiff::civil::Weekday::Sunday {
        start_day = start_day.yesterday().unwrap();
    }

    // カレンダーの日付を格納する場所
    let mut days = Vec::<DayState>::new();
    let mut count_days = 0;

    // カレンダーの日付を進める
    while start_day < first_day
        || start_day.month() == first_day.month()
        || start_day.weekday() != jiff::civil::Weekday::Sunday
        || count_days < MAX_CALENDAR_DAYS
    {
        days.push(DayState {
            number: start_day.day(),
            current_month: start_day.month() == first_day.month(),
            date: start_day,
        });

        // 次の日を取得する
        start_day = start_day.tomorrow().unwrap();

        count_days += 1;
    }

    days
}
