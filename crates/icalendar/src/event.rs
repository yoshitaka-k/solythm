#[derive(Debug, Clone)]
pub struct DateTime {
    value: String,
    timezone: Option<String>,
}
impl DateTime {
    fn new() -> Self {
        Self {
            value: String::new(),
            timezone: None,
        }
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn timezone(&self) -> Option<&str> {
        self.timezone.as_deref()
    }

    pub(crate) fn set_value(&mut self, value: &str) {
        self.value = value.to_string();
    }

    pub(crate) fn set_timezone(&mut self, timezone: &str) {
        self.timezone = Some(timezone.to_string());
    }
}

/// イベント構造体
#[derive(Debug, Clone)]
pub struct Event {
    start: DateTime,
    end: DateTime,
    summary: String,
}
impl Event {
    /// 新しいインスタンスを作成する
    /// * `return` 新しいインスタンス
    pub fn new() -> Self {
        Self {
            start: DateTime::new(),
            end: DateTime::new(),
            summary: String::new(),
        }
    }

    pub fn start(&self) -> &DateTime {
        &self.start
    }

    pub fn end(&self) -> &DateTime {
        &self.end
    }

    pub fn summary(&self) -> &str {
        &self.summary
    }

    pub(crate) fn start_mut(&mut self) -> &mut DateTime {
        &mut self.start
    }

    pub(crate) fn end_mut(&mut self) -> &mut DateTime {
        &mut self.end
    }

    pub(crate) fn set_summary(&mut self, summary: &str) {
        self.summary = summary.to_string();
    }
}
