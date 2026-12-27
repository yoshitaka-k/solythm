mod icalendar;
mod event;

pub use icalendar::ICalendar;

/// ブロックの始まり
const BEGIN: &str = "BEGIN:";
/// ブロックの終わり
const END: &str = "END:";
/// タイムゾーンブロックの名前（BEGIN:VTIMEZONE 〜 END:VTIMEZONE）
const VTIMEZONE: &str = "VTIMEZONE";
/// イベントブロックの名前（BEGIN:VEVENT 〜 END:VEVENT）
const VEVENT: &str = "VEVENT";
/// アラームブロックの名前（BEGIN:VALARM 〜 END:VALARM）
const VALARM: &str = "VALARM";

// タイムゾーン

/// タイムゾーン
const TZID: &str = "TZID";

// イベント

/// 開始
const DTSTART: &str = "DTSTART";
/// 終了
const DTEND: &str = "DTEND";
/// タイトル
const SUMMARY: &str = "SUMMARY";
