use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use crate::{
    BEGIN, END, VEVENT, VALARM,
    DTSTART, DTEND, SUMMARY,
};

/// イベント構造体
#[derive(Debug, Clone)]
pub struct Event {
    pub start: String,
    pub end: String,
    pub summary: String,
}
impl Event {
    fn new() -> Self {
        Self {
            start: String::new(),
            end: String::new(),
            summary: String::new(),
        }
    }
}

/// iCalendar ファイルを解析する構造体
///
/// ファイルを読み込んで、イベントブロックを解析して返す
/// 返り値は Vec<Event> で、各要素はイベントの情報
pub struct ICalendar {
    path: PathBuf,
}

impl ICalendar {
    /// 新しいインスタンスを作成する
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
        }
    }

    /// パースする
    ///
    /// ファイルを読み込んで、イベントブロックを解析して返す
    /// 返り値は Vec<Event> で、各要素はイベントの情報
    pub fn parse(&mut self) -> Vec<Event> {
        let mut is_event = false;
        let mut is_alarm = false;
        let mut event = Event::new();
        let mut events = Vec::<Event>::new();

        let results = self.read_lines();
        for line in &results {
            // BEGIN:VEVENT で始まる行はブロックを新規作成
            if self.is_begin(line, VEVENT) {
                is_event = true;
                event = Event::new();

            // END:VEVENT で始まる行はブロックを保存
            } else if self.is_end(line, VEVENT) {
                is_event = false;
                events.push(event.clone());

            // is_event が true の場合は Event に追加
            } else if is_event {
                // BEGIN:VALARM で始まる行を判定
                if self.is_begin(line, VALARM) {
                    is_alarm = true;

                // END:VALARM で始まる行を判定
                } else if self.is_end(line, VALARM) {
                    is_alarm = false;
                    continue;
                }
                // アラームブロックの場合はスキップ
                if is_alarm { continue; }

                // 開始
                match line.starts_with(DTSTART) {
                    true => {
                        if let Some(value) = self.split_value(line) {
                            event.start = value;
                        }
                    },
                    false => (),
                }
                // 終了
                match line.starts_with(DTEND) {
                    true => {
                        if let Some(value) = self.split_value(line) {
                            event.end = value;
                        }
                    },
                    false => (),
                }
                // タイトル
                match line.starts_with(SUMMARY) {
                    true => {
                        if let Some(value) = self.split_value(line) {
                            event.summary = value;
                        }
                    },
                    false => (),
                }
            }
        }

        events
    }

    /// ブロックの始まりを判定する
    ///
    /// 行が BEGIN: で始まり、ブロックの名前が一致する場合は true
    /// それ以外は false
    fn is_begin(&self, line: &str, block: &str) -> bool {
        line.strip_prefix(BEGIN) == Some(block)
    }

    /// ブロックの終わりを判定する
    ///
    /// 行が END: で始まり、ブロックの名前が一致する場合は true
    /// それ以外は false
    fn is_end(&self, line: &str, block: &str) -> bool {
        line.strip_prefix(END) == Some(block)
    }

    /// 値を分割する
    ///
    /// 行を : で分割して、値を返す
    /// 返り値は Option<String> で、値が存在しない場合は None
    fn split_value(&self, line: &str) -> Option<String> {
        line.split_once(":").map(|(_, value)| value.to_string())
    }

    /// ファイルを読み込む
    ///
    /// ファイルを読み込んで、改行されている場合は前の行に追加する
    /// 改行されていない場合は新しい行として追加する
    /// 返り値は Vec<String> で、各要素は行の文字列
    fn read_lines(&self) -> Vec<String> {
        let file = File::open(&self.path).unwrap();
        let reader = BufReader::new(file);

        let with_prefix = [b" ", b"\t"];
        let strip_prefix = [' ', '\t'];

        let mut contents = Vec::<Vec<u8>>::new();

        for result in reader.lines().map(
            |line| line.unwrap()
        ).collect::<Vec<String>>() {
            // 改行されている場合
            if with_prefix
                .iter()
                .any(|&p| result.as_bytes().starts_with(p))
            {
                if let Some(last) = contents.last_mut() {
                    let line = strip_prefix
                        .iter()
                        .find_map(|&p| result.strip_prefix(p))
                        .unwrap();
                    last.extend(line.bytes());
                }
            } else {
                contents.push(result.into_bytes());
            }
        }

        // String に変換
        let mut results = Vec::<String>::new();
        for content in contents {
            results.push(String::from_utf8(content).unwrap());
        }

        results
    }
}
