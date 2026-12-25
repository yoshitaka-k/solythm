mod icalendar;
pub use icalendar::ICalendar;

/// ブロックの始まり
const BEGIN: &str = "BEGIN:";
/// ブロックの終わり
const END: &str = "END:";
/// イベントブロックの名前（BEGIN:VEVENT 〜 END:VEVENT）
const VEVENT: &str = "VEVENT";
/// アラームブロックの名前（BEGIN:VALARM 〜 END:VALARM）
const VALARM: &str = "VALARM";

// イベント

/// 開始
const DTSTART: &str = "DTSTART";
/// 終了
const DTEND: &str = "DTEND";
/// タイトル
const SUMMARY: &str = "SUMMARY";
