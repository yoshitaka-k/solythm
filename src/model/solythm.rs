use rusqlite::{Connection, OptionalExtension};
use crate::{error, model};

/// Solythm のモデル
pub(crate) struct Solythm {
    conn: Connection,
}

/// public methods
impl Solythm {
    /// 新しい Solythm のモデルを作成
    pub fn new() -> Self {
        Self {
            conn: model::Model::connection(),
        }
    }

    /// レコード一覧を取得
    /// * `return`: Solythm のリセット日と気持ちよさ指数
    pub fn get_all(&self) -> error::Result<Vec<(String, u32)>> {
        self.get_records()
    }
}

/// private methods
impl Solythm {
    /// Solythm 一覧を取得
    /// * `return`: Solythm のリセット日と気持ちよさ指数
    fn get_records(&self) -> error::Result<Vec<(String, u32)>> {
        let mut stmt = self.conn
            .prepare("SELECT `reset_date`, `score` FROM `solythm`")
            .map_err(|e| error::SolythmError::database_error(e.to_string()))?;

        let rows = stmt.query_map([], |row| {
            let reset_date: String = row.get(0)?;
            let score: u32 = row.get(1)?;
            Ok((reset_date, score))
        }).map_err(|e| error::SolythmError::database_error(e.to_string()))?;

        let mut results = Vec::new();
        for row in rows {
            let (reset_date, score) = row.map_err(|e| error::SolythmError::database_error(e.to_string()))?;
            results.push((reset_date, score));
        }

        Ok(results)
    }

    /// クエリを実行して結果を取得
    /// * `stmt`: ステートメント
    /// * `reset_date`: Solythm のリセット日
    /// * `return`: 結果
    fn query_row(&self,
        stmt: &mut rusqlite::Statement<'_>,
        reset_date: &String,
    ) -> error::Result<Option<u32>> {
        let reset_date = reset_date.to_string();
        if reset_date.is_empty() { return Ok(None); }

        // 該当行がなければ None にする
        let result: Option<i64> = stmt
            .query_row([&reset_date], |row| row.get(0))
            .optional()
            .map_err(|e| error::SolythmError::database_error(e.to_string()))?;

        // println!("{}", stmt.expanded_sql().unwrap_or_default());

        Ok(result.map(|result| result as u32))
    }

    /// Solythm を保存
    /// * `reset_date`: Solythm のリセット日
    /// * `score`: Solythm の気持ちよさ指数
    /// * `return`: 成功したかどうか
    fn insert_score(&mut self,
        reset_date: &String,
        score: Option<u32>,
    ) -> error::Result<bool> {
        // パラメータを準備
        let reset_date = reset_date.to_string();
        if reset_date.is_empty() { return Ok(false); }

        let score = score.map(|score| score.to_string()).unwrap_or_default();

        let created_at = chrono::Local::now().to_string();
        let updated_at = chrono::Local::now().to_string();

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

    /// Solythm を更新
    /// * `id`: Solythm のID
    /// * `score`: Solythm の気持ちよさ指数
    /// * `return`: 成功したかどうか
    fn update_score(&mut self,
        id: usize,
        score: u32,
    ) -> error::Result<bool> {
        // パラメータを準備
        let updated_at = chrono::Local::now().to_string();

        // SQL を準備
        let mut stmt = self.conn.prepare(
            "UPDATE `solythm` SET
                `score` = ?,
                `updated_at` = ?
                WHERE `id` = ?"
        ).map_err(|e| error::SolythmError::database_error(e.to_string()))?;

        // ステートメントを実行
        stmt.execute([
            &score.to_string(),
            &updated_at,
            &id.to_string()
        ]).map_err(|e| {
            error::SolythmError::database_error(e.to_string())
        })?;

        // println!("{}", stmt.expanded_sql().unwrap_or_default());

        Ok(true)
    }
}
