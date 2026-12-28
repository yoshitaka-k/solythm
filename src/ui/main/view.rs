use crate::{state, event};
use crate::ui::{modal, setting};
use crate::ui::main::{top, bottom, middle};

/// メイン画面を描画
/// * `ui` - UI
/// * `state` - アプリケーションの状態
/// * `main_actions` - 処理予約されたアクション
/// * `setting_actions` - 処理予約されたアクション
pub(crate) fn view(
    ui: &mut egui::Ui,
    state: &mut state::State,
    main_actions: &mut Vec<event::MainAction>,
    setting_actions: &mut Vec<event::SettingAction>,
) {
    // トップメニューバーを描画
    top::view(
        ui,
        main_actions,
    );

    // 下部メニューバーを描画
    bottom::view(
        ui,
        &state.main,
        &state.solythm,
    );

    // 中央パネルを描画
    middle::view(
        ui,
        state,
        main_actions,
    );

    // 削除確認モーダルを描画
    if state.remove_token.open {
        modal::remove(
            ui.ctx(),
            &state.config,
            &mut state.remove_token,
            main_actions,
        );
    }

    // エラーメッセージを描画
    if state.error_token.open {
        modal::error(
            ui.ctx(),
            &mut state.error_token,
        );
    }

    // 設定ウィンドウを描画している場合は描画しない
    if state.setting_token.open {
        setting::view(
            ui,
            state,
            setting_actions,
        );
    }
}

