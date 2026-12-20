use crate::{error, event, state, ui};
use crate::event::button;

/// イベントを処理
/// * `ctx` - コンテキスト
/// * `state` - 状態
/// * `jobs` - ジョブ
/// * `action` - イベントアクション
pub(crate) fn handle(
    ui: &egui::Ui,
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
        event::EventAction::MoveMonth { id, direction } => {
            let history_state = &mut state.main.history;

            // 年が1未満か2050より大きい場合、何もしない
            if history_state.year < 2020 as i16 || history_state.year > 2050 as i16 {
                return Ok(());
            }

            // 月を移動する
            let month = history_state.month + direction as i8;

            // 月が1未満の場合、年を1減らして月を12にする
            if month < 1 {
                history_state.year -= 1;
                history_state.month = 12;

            // 月が12より大きい場合、年を1増やして月を1にする
            } else if month > 12 {
                history_state.year += 1;
                history_state.month = 1;

            // 月が1から12の場合、月を更新する
            } else {
                history_state.month = month;
            }

            // 日付が月の最後の日を超えている場合、日付を月の最後の日にする
            if history_state.day > ui::last_day_of_month(history_state.year, history_state.month) {
                history_state.day = ui::last_day_of_month(history_state.year, history_state.month);
            }

            // 日付の状態を保存する
            ui.data_mut(|data| data.insert_temp(id, history_state.clone()));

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
    }
}
