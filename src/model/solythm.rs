use rusqlite::{Connection};
use crate::{error, model};

/// Solythm のモデル
#[derive(Debug)]
pub(crate) struct Solythm {
    pub id: u32,
    pub reset_date: jiff::civil::Date,
    pub score: u32,
}

/// Solythm のモデル
///
/// Solythm テーブルの構造
/// * id: 主キー
/// * reset_date: リセット日
/// * score: 気持ちよさ指数（0が未設定、1~5が気持ちよさ指数の値）
/// * created_at: 作成日時
/// * updated_at: 更新日時
pub(crate) struct Solythms {
    conn: Connection,
}

/// public methods
impl Solythms {
    /// 新しい Solythm のモデルを作成
    pub fn new() -> Self {
        Self {
            conn: model::Model::connection(),
        }
    }

    /// リセット日と気持ちよさ指数を追加
    /// * `date` - リセット日
    /// * `score` - 気持ちよさ指数
    /// * `return` - 成功したかどうか
    pub fn save(&mut self,
        date: &String,
        score: u32,
    ) -> error::Result<bool> {
        // パラメータを準備
        let date = date.to_string();
        if date.is_empty() { return Ok(false); }

        self.insert_score(&date, &score.to_string())
    }

    /// レコード一覧を取得
    /// * `return`: Solythm のリセット日と気持ちよさ指数
    pub fn get_lastdate(&self) -> error::Result<Vec<model::Solythm>> {
        self.get_lastdate_record()
    }

    /// レコード一覧を取得
    /// * `return`: Solythm のリセット日と気持ちよさ指数
    pub fn get_all(&self) -> error::Result<Vec<model::Solythm>> {
        self.get_all_record()
    }
}

/// private methods
impl Solythms {
    /// Solythm の最後のレコードを取得
    /// * `return`: Solythm のリセット日と気持ちよさ指数
    fn get_lastdate_record(&self) -> error::Result<Vec<model::Solythm>> {
        let mut stmt = self.conn.prepare(
            "SELECT `id`, `reset_date`, `score`
                FROM `solythm`
                ORDER BY `reset_date` DESC, `id` DESC
                LIMIT 1"
            ).map_err(|e| error::SolythmError::database_error(e.to_string()))?;

        let rows = stmt.query_map([], |row| {
            let id: u32 = row.get(0)?;
            let date: String = row.get(1)?;
            let score: u32 = row.get(2)?;
            Ok((id, date, score))
        }).map_err(|e| error::SolythmError::database_error(e.to_string()))?;

        let mut results = Vec::new();
        for row in rows {
            let (id, date, score) = row.map_err(|e| {
                error::SolythmError::database_error(e.to_string())
            })?;
            results.push(model::Solythm {
                id,
                reset_date: date.parse::<jiff::civil::Date>().map_err(|e| {
                    error::SolythmError::database_error(e.to_string())
                })?,
                score,
            });
        }

        Ok(results)
    }

    /// Solythm のレコード一覧を取得
    /// * `return`: Solythm のリセット日と気持ちよさ指数
    fn get_all_record(&self) -> error::Result<Vec<model::Solythm>> {
        let mut stmt = self.conn.prepare(
            "SELECT `id`, `reset_date`, `score`
                FROM `solythm`
                ORDER BY `reset_date` DESC, `id` DESC"
            ).map_err(|e| error::SolythmError::database_error(e.to_string()))?;

        let rows = stmt.query_map([], |row| {
            let id: u32 = row.get(0)?;
            let date: String = row.get(1)?;
            let score: u32 = row.get(2)?;
            Ok((id, date, score))
        }).map_err(|e| error::SolythmError::database_error(e.to_string()))?;

        let mut results = Vec::new();
        for row in rows {
            let (id, date, score) = row.map_err(|e| {
                error::SolythmError::database_error(e.to_string())
            })?;
            results.push(model::Solythm {
                id,
                reset_date: date.parse::<jiff::civil::Date>().map_err(|e| {
                    error::SolythmError::database_error(e.to_string())
                })?,
                score,
            });
        }

        Ok(results)
    }

    /// Solythm を保存
    /// * `reset_date`: Solythm のリセット日
    /// * `score`: Solythm の気持ちよさ指数
    /// * `return`: 成功したかどうか
    fn insert_score(&mut self,
        reset_date: &String,
        score: &String,
    ) -> error::Result<bool> {
        // パラメータを準備
        let created_at = jiff::Zoned::now().to_string();
        let updated_at = jiff::Zoned::now().to_string();

        // ステートメントを準備
        let mut stmt = self.conn.prepare(
        "INSERT INTO `solythm` (
            `reset_date`,
            `score`,
            `created_at`,
            `updated_at`
        ) VALUES (?, ?, ?, ?)").map_err(|e| {
            error::SolythmError::database_error(e.to_string())
        })?;

        // ステートメントを実行
        stmt.execute([
            &reset_date,
            &score,
            &created_at,
            &updated_at
        ]).map_err(|e| {
            error::SolythmError::database_error(e.to_string())
        })?;

        // println!("{}", stmt.expanded_sql().unwrap_or_default());

        Ok(true)
    }
}
