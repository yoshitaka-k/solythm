use jiff::ToSpan;
use crate::{error, event, state};
use crate::event::button;

/// メイン画面のイベントを処理
/// * `state` - 状態
/// * `jobs` - ジョブ
/// * `action` - イベントアクション
pub(crate) fn main_handle(
    state: &mut state::State,
    _jobs: &mut state::Jobs,
    action: event::MainAction,
) -> error::Result<()> {
    match action {
        // 設定ウィンドウを表示
        event::MainAction::SettingOpen(pos) => {
            button::setting_open(&mut state.setting_token, pos);
            Ok(())
        },
        // 現在の気持ちよさ指数を取得
        event::MainAction::Now { date, score } => {
            if let Err(e) = state.solythm.save(&date, score) {
                log::error!("Failed to save solythm: {}", e);
                return Err(e);
            }
            // 気持ちよさ指数をリセット
            state.main.score = state::DEFAULT_SCORE;
            Ok(())
        }
        // 月を移動
        event::MainAction::MoveMonth { direction } => {
            let date = &mut state.main.date;

            // 月を移動
            *date = date.checked_add(direction.offset().month()).map_err(|e| {
                log::error!("Failed to move month: {}", e);
                error::SolythmError::date_error(format!("Failed to move month: {}", e))
            })?;

            Ok(())
        }
        // 日付のソリズムを削除
        event::MainAction::RemoveRecord(record_id) => {
            if let Err(e) = state.solythm.remove(record_id) {
                log::error!("Failed to remove solythm: {}", e);
                return Err(e);
            }
            Ok(())
        }
    }
}

/// 設定ウィンドウのイベントを処理
/// * `state` - 状態
/// * `jobs` - ジョブ
/// * `action` - イベントアクション
pub(crate) fn setting_handle(
    state: &mut state::State,
    jobs: &mut state::Jobs,
    action: event::SettingAction,
) -> error::Result<()> {
    match action {
        // 設定ウィンドウを閉じる
        event::SettingAction::SettingClose => {
            state.setting_token.import_step = state::ImportStep::Close;
            state.setting_token.export_step = state::ExportStep::Close;
            state.setting_token.remove_step = state::RemoveAllStep::Close;

            state.setting_token.open = false;
            Ok(())
        },
        // アップデート確認ボタンが押されたらアップデート確認を行う
        event::SettingAction::CheckForUpdate => {
            jobs.update_job.run();
            Ok(())
        }
        // インポートボタンが押されたらインポートを行う
        event::SettingAction::ImportConfirm { path, mode } => {
            // インポートの準備を行う
            if let Err(e) = state.solythm.import_confirm(&state.config, &path, &mode) {
                log::error!("Failed to import solythm: {}", e);
                state.setting_token.import_step = state::ImportStep::Close;
                return Err(e);
            }
            // インポート確認モーダルを表示
            if state.solythm.imports_len() == 0 {
                state.setting_token.import_step = state::ImportStep::NotFound;
            } else {
                state.setting_token.import_step = state::ImportStep::Confirm { mode: mode };
            }

            Ok(())
        }
        // インポートを実行
        event::SettingAction::ImportExecute { mode } => {
            if let Err(e) = state.solythm.import_execute(&mode) {
                log::error!("Failed to import solythm: {}", e);
                state.setting_token.import_step = state::ImportStep::Close;
                return Err(e);
            }
            // インポート完了モーダルを表示
            state.setting_token.import_step = state::ImportStep::Completed;
            Ok(())
        }
        // エクスポートを実行
        event::SettingAction::ExportExecute { path } => {
            if let Err(e) = state.solythm.export_execute(&state.config, &path) {
                log::error!("Failed to export solythm: {}", e);
                state.setting_token.export_step = state::ExportStep::Close;
                return Err(e);
            }
            state.setting_token.export_step = state::ExportStep::Completed;
            Ok(())
        }
        // すべてのデータを削除
        event::SettingAction::RemoveAll => {
            if let Err(e) = state.solythm.remove_all() {
                log::error!("Failed to remove all solythm: {}", e);
                state.setting_token.remove_step = state::RemoveAllStep::Close;
                return Err(e);
            }
            state.setting_token.remove_step = state::RemoveAllStep::Completed;
            Ok(())
        }
    }
}
