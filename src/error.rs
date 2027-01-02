use std::{error, fmt, io};

pub type Result<T> = std::result::Result<T, SolythmError>;

#[derive(Debug)]
pub enum SolythmError {
    DateError(String, String, u32),
    DatabaseError(String, String, u32),
    InvalidVersion(String, u32),
    ImportError(String, String, u32),
    ExportError(String, String, u32),
    Io(io::Error, String, u32),
}

/// SolythmError を表示
impl fmt::Display for SolythmError {
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
        let code = self.code();
        match self {
            SolythmError::DateError(e, _, _) => write!(fmt, "[{}] Date error: {}", code, e),
            SolythmError::DatabaseError(e, _, _) => write!(fmt, "[{}] Database error: {}", code, e),
            SolythmError::InvalidVersion(_, _) => write!(fmt, "[{}] Invalid version", code),
            SolythmError::ImportError(e, _, _) => write!(fmt, "[{}] Import error: {}", code, e),
            SolythmError::ExportError(e, _, _) => write!(fmt, "[{}] Export error: {}", code, e),
            SolythmError::Io(e, _, _) => write!(fmt, "[{}] IO error: {}", code, e),
        }
    }
}

/// SolythmError を表示
impl error::Error for SolythmError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match *self {
            SolythmError::DateError(_, _, _) => None,
            SolythmError::DatabaseError(_, _, _) => None,
            SolythmError::InvalidVersion(_, _) => None,
            SolythmError::ImportError(_, _, _) => None,
            SolythmError::ExportError(_, _, _) => None,
            SolythmError::Io(_, _, _) => None,
        }
    }
}

/// std::io::Error を SolythmError に変換
impl From<io::Error> for SolythmError {
    #[track_caller]
    fn from(e: io::Error) -> Self {
        Self::io(e)
    }
}

impl SolythmError {
    /// 呼び出し元のファイル名と行番号
    /// * `return` - 呼び出し元のファイル名と行番号
    #[track_caller]
    fn caller() -> (String, u32) {
        let location = std::panic::Location::caller();
        (location.file().to_string(), location.line())
    }

    /// 日付エラー
    /// * `message` - エラーメッセージ
    /// * `return` - 日付エラー
    #[track_caller]
    pub fn date_error(message: impl Into<String>) -> Self {
        let (file, line) = Self::caller();
        Self::DateError(message.into(), file, line)
    }

    /// データベースエラー
    /// * `message` - エラーメッセージ
    /// * `return` - データベースエラー
    #[track_caller]
    pub fn database_error(message: impl Into<String>) -> Self {
        let (file, line) = Self::caller();
        Self::DatabaseError(message.into(), file, line)
    }

    /// バージョンが不正
    /// * `return` - バージョンが不正
    #[track_caller]
    pub fn invalid_version() -> Self {
        let (file, line) = Self::caller();
        Self::InvalidVersion(file, line)
    }

    /// インポートエラー
    /// * `message` - エラーメッセージ
    /// * `return` - インポートエラー
    #[track_caller]
    pub fn import_error(message: impl Into<String>) -> Self {
        let (file, line) = Self::caller();
        Self::ImportError(message.into(), file, line)
    }

    /// エクスポートエラー
    /// * `message` - エラーメッセージ
    /// * `return` - エクスポートエラー
    #[track_caller]
    pub fn export_error(message: impl Into<String>) -> Self {
        let (file, line) = Self::caller();
        Self::ExportError(message.into(), file, line)
    }

    /// IO エラー
    /// * `error` - IO エラー
    /// * `return` - IO エラー
    #[track_caller]
    pub fn io(error: io::Error) -> Self {
        let (file, line) = Self::caller();
        Self::Io(error, file, line)
    }

    /// 発生箇所のファイル名と行番号
    /// * `return` - ファイル名と行番号
    #[cfg(test)]
    pub fn location(&self) -> (&str, u32) {
        match self {
            Self::DatabaseError(_, file, line)
            | Self::InvalidVersion(file, line)
            | Self::ImportError(_, file, line)
            | Self::ExportError(_, file, line)
            | Self::Io(_, file, line)
            => (file, *line),
        }
    }

    /// エラーコード
    /// エラー項目・ファイル名・行番号を組み合わせて作る
    /// * `return` - エラーコード
    pub fn code(&self) -> String {
        match self {
            Self::DateError(_, f, l) => format!("DT_{}_{}", Self::file_to_code(f), l),
            Self::DatabaseError(_, f, l) => format!("DB_{}_{}", Self::file_to_code(f), l),
            Self::InvalidVersion(f, l) => format!("IVE_{}_{}", Self::file_to_code(f), l),
            Self::ImportError(_, f, l) => format!("IMP_{}_{}", Self::file_to_code(f), l),
            Self::ExportError(_, f, l) => format!("EXP_{}_{}", Self::file_to_code(f), l),
            Self::Io(_, f, l) => format!("IO_{}_{}", Self::file_to_code(f), l),
        }
    }

    /// ファイルパスからコードを作る
    /// `src/` 以降を `/` と `_` で区切り、各語の頭文字をつなぐ
    /// 語が1つならその語をそのまま大文字にする。`mod` は除く
    /// * `file` - ファイルパス
    /// * `return` - コード
    fn file_to_code(file: &str) -> String {
        let normalized = file.replace('\\', "/");
        let relative = normalized
            .rsplit_once("src/")
            .map(|(_, rest)| rest)
            .unwrap_or(normalized.as_str());
        let words: Vec<&str> = relative
            .trim_end_matches(".rs")
            .split(['/', '_'])
            .filter(|word| !word.is_empty() && *word != "mod")
            .collect();

        match words.as_slice() {
            [] => "UNKNOWN".to_string(),
            [word] => word.to_uppercase(),
            words => words
                .iter()
                .filter_map(|word| word.chars().next())
                .flat_map(|ch| ch.to_uppercase())
                .collect(),
        }
    }
}

// tests ディレクトリ直下は別クレートになって、非公開関数が呼べないので、
// 子モジュールとして読むためのパスを指定する
#[cfg(test)]
#[path = "../tests/unit/error.rs"]
mod tests;
