use jiff::ToSpan;
use crate::{error, event, state};
use crate::event::button;

/// イベントを処理
/// * `state` - 状態
/// * `jobs` - ジョブ
/// * `action` - イベントアクション
pub(crate) fn handle(
    state: &mut state::State,
    jobs: &mut state::Jobs,
    action: event::EventAction,
) -> error::Result<()> {
    match action {
        // 設定ウィンドウを表示
        event::EventAction::SettingOpen(pos) => {
            button::setting_open(&mut state.setting_token, pos);
            Ok(())
        },
        // 設定ウィンドウを閉じる
        event::EventAction::SettingClose => {
            state.setting_token.open = false;
            Ok(())
        },
        // アップデート確認ボタンが押されたらアップデート確認を行う
        event::EventAction::CheckForUpdate => {
            jobs.update_job.run();
            Ok(())
        }
        // 現在の気持ちよさ指数を取得
        event::EventAction::Now { date, score } => {
            if let Err(e) = state.solythm.save(&date, score) {
                log::error!("Failed to save solythm: {}", e);
                return Err(e);
            }
            Ok(())
        }
        // 月を移動
        event::EventAction::MoveMonth { direction } => {
            let date = &mut state.main.date;

            // 月を移動
            *date = date.checked_add(direction.offset().month()).map_err(|e| {
                log::error!("Failed to move month: {}", e);
                error::SolythmError::date_error(format!("Failed to move month: {}", e))
            })?;

            Ok(())
        }
        // 日付のソリズムを削除
        event::EventAction::RemoveRecord(record_id) => {
            if let Err(e) = state.solythm.remove(record_id) {
                log::error!("Failed to remove solythm: {}", e);
                return Err(e);
            }
            Ok(())
        }
        // インポートボタンが押されたらインポートを行う
        event::EventAction::Import { path, mode } => {
            if let Err(e) = state.solythm.import(&state.config, path, mode) {
                log::error!("Failed to import solythm: {}", e);
                return Err(e);
            }
            Ok(())
        }
        // すべてのデータを削除
        event::EventAction::RemoveAll => {
            if let Err(e) = state.solythm.remove_all() {
                log::error!("Failed to remove all solythm: {}", e);
                state.setting_token.remove_all = state::RemoveAllStep::Close;
                return Err(e);
            }
            state.setting_token.remove_all = state::RemoveAllStep::Completed;
            Ok(())
        }
    }
}
