use crate::{state, config, lang, ui, event, update, solythm};
use crate::event::input;

/// レンダーを管理する構造体
pub struct Render {
    /// アプリケーションの状態
    state: state::State,

    /// ジョブ
    jobs: state::Jobs,

    /// 処理予約されたアクション
    main_actions: Vec<event::MainAction>,

    /// 設定ウィンドウの処理予約されたアクション
    setting_actions: Vec<event::SettingAction>,
}

/// Render の実装
impl Render {
    /// 新しい Render を作成
    /// * `cc` - 作成コンテキスト
    /// * `config` - 設定
    /// * `return` - Render のインスタンス
    pub fn new(cc: &eframe::CreationContext<'_>, config: config::Config) -> Self {
        // フォントと SVG ローダーを追加
        ui::install(&cc.egui_ctx);

        // スタイルを設定
        cc.egui_ctx.global_style_mut(|style| {
            // ラベルを選択できないようにする
            style.interaction.selectable_labels = false;
        });

        // 前回保存した Config があれば復元（なければ引数の config を使う）
        let config = cc.storage
            .and_then(|storage| eframe::get_value(storage, eframe::APP_KEY))
            .unwrap_or(config);

        // 言語を設定
        lang::set(config.language());

        // テーマを設定
        cc.egui_ctx.set_visuals(config.theme().visuals());

        // アプリケーションの状態を作成
        let state = state::State {
            config,

            remove_token: state::RemoveToken::new(),
            setting_token: state::SettingToken::new(),
            error_token: state::ErrorToken::new(),

            main: state::MainState::new(),

            solythm: solythm::Solythm::new(),
        };

        // ジョブを作成
        let jobs = state::Jobs {
            update_job: update::UpdateJob::new(cc.egui_ctx.clone()),
        };

        // Render のインスタンスを作成
        Self {
            state,
            jobs,
            main_actions: Vec::new(),
            setting_actions: Vec::new(),
        }
    }
}

/// eframe::App の実装
impl eframe::App for Render {
    /// 終了前に Config の状態を保存
    /// * `storage` - ストレージ
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, &self.state.config);
    }

    /// メモリを永続化するかどうか
    ///
    /// egui の内部メモリ（ウィンドウ位置、サイズ、開閉状態など）を永続化するかどうかを返す
    ///
    /// * `return` - 永続化するかどうか
    fn persist_egui_memory(&self) -> bool {
        false
    }

    /// ユーザーインターフェースを描画
    /// * `ui` - ユーザーインターフェース
    /// * `frame` - フレーム
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // ジョブの結果を反映
        self.jobs_result();

        // 入力イベントを処理
        self.input_events(ui);

        // ファイル一覧のアクションを処理
        self.process_pending_actions(ui);

        // メインウィンドウを表示
        ui::draw(
            ui,
            &mut self.state,
            &mut self.main_actions,
            &mut self.setting_actions,
        );
    }
}

/// ファイル一覧のアクションを処理
impl Render {
    /// 入力イベントを処理
    /// * `ui` - UI
    fn input_events(&mut self, ui: &mut egui::Ui) {
        // Command + Comma キーが押されたら設定ウィンドウを開く
        input::command_comma(ui, &mut self.main_actions);
    }

    /// ジョブの結果を反映
    fn jobs_result(&mut self) {
        // 更新結果を取得
        self.jobs.update_job.result(&mut self.state.setting_token.update);
    }

    /// 処理予約されたアクションを処理
    /// * `ui` - UI
    fn process_pending_actions(&mut self, ui: &egui::Ui) {
        // 処理予約されたアクションを取り出して空にする
        let mut pending_actions = std::mem::take(&mut self.main_actions);

        // 取り出されたアクションを処理
        for action in pending_actions.drain(..) {
            if let Err(e) = event::main_handle(&mut self.state, &mut self.jobs, action) {
                log::error!("Error processing action: {}", e);
                self.state.error_token.open = true;
                self.state.error_token.value = Some(e);
            }

            // 再描画を要求
            ui.ctx().request_repaint();
        }

        // 設定ウィンドウの処理予約されたアクションを処理する
        let mut pending_actions = std::mem::take(&mut self.setting_actions);
        for action in pending_actions.drain(..) {
            if let Err(e) = event::setting_handle(&mut self.state, &mut self.jobs, action) {
                log::error!("Error processing action: {}", e);
                self.state.setting_token.error.open = true;
                self.state.setting_token.error.value = Some(e);
            }
            ui.ctx().request_repaint();
        }
    }
}
