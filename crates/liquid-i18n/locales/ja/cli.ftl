## Cli. Missing translations use the English catalog.

cli-cmd-profiles = 新しく受け付けるジョブの転送プロファイルを管理します。

cli-cmd-profiles-list = 保存済みの転送プロファイルを一覧表示します。

cli-cmd-profiles-inspect = 転送プロファイルの各項目とリビジョンを表示します。

cli-cmd-profiles-create = 再利用できる転送プロファイルを作成します。

cli-cmd-profiles-edit = プロファイルの指定した項目を編集します。受付済みのジョブは元の設定を保持します。

cli-cmd-profiles-remove = UUID とリビジョンで指定したプロファイルを削除します。

cli-cmd-transfer-defaults = ジョブが継承する転送設定の既定値を確認・変更します。

cli-cmd-transfer-defaults-get = 現在の転送設定の既定値とリビジョンを表示します。

cli-cmd-transfer-defaults-set = 指定した転送設定の既定値を更新します。

cli-cmd-options = 停止中のジョブの設定をプレビュー、適用、またはリセットします。

cli-cmd-options-preview = ジョブを変更せずに、実際に使われる設定とその設定元を確認します。

cli-cmd-options-apply = 確認したリビジョンのジョブに変更を適用します。

cli-cmd-options-reset = 現在のプロファイルから指定した項目を再適用します。項目を省略すると、ジョブは変更されません。

cli-cmd-links = リンクのバッチを準備、確認し、受け付けます。

cli-cmd-links-create = ダウンロードを開始せずにバッチを作成して保存します。最大 8 個の UTF-8 ファイルを読み込みます。標準入力を使うには - を指定します。

cli-cmd-links-list = このプロファイルに保存したバッチを一覧表示します。

cli-cmd-links-inspect = 項目、選択状態、重複と判断した根拠、機密情報を伏せた処理結果を確認します。

cli-cmd-links-queue = 保留中の行のキューと設定を変更します。受付済みの行のジョブはそのままです。

cli-cmd-links-edit = 保存先を編集するか、以前の URL を表示せずに新しい URL を指定します。

cli-cmd-links-select = ID で行を選択または選択解除します。確認したバッチ全体を対象にするには --all を指定します。

cli-cmd-links-submit = 選択した行を受け付けます。保存だけするには --hold、転送を開始するには --start を指定します。

cli-cmd-links-remove = バッチのメタデータを削除します。ジョブとファイルは保持します。

cli-cmd-replace-source = 転送元を変更し、先頭からやり直します。部分ファイルと照合用の SHA-256 は保持します。

cli-cmd-renew-source = 同じ内容のリソースであることを再確認できた場合のみ、更新したリンクで再開します。

cli-cmd-policy = 停止中またはキュー内のジョブについて、ポリシーの指定した項目を編集します。

cli-cmd-mirrors = 代替の転送元を最大 4 件まで指定し直します。URL をすべて省略すると一覧を消去します。

cli-cmd-limits = プロファイルで共有する上限を確認・変更します。

cli-cmd-limits-show = プロファイルのリソース上限と速度制限を表示します。

cli-cmd-limits-set = 指定した上限を適用します。省略した項目は保持します。

cli-cmd-storage = 種類ごとにストレージの論理上限を確認・変更します。

cli-cmd-storage-quotas = プロファイルのメタデータ上限と予約容量を管理します。

cli-cmd-storage-quotas-show = 論理上限、使用済みバイト数、予約容量を表示します。

cli-cmd-storage-quotas-set = バイト単位の論理上限を更新します。上限を下げても既存の予約容量は保持します。

cli-cmd-events = 永続化された変更を NDJSON で監視します。カーソルの有効期限が切れたら再同期します。

cli-cmd-daemon-stop = このプロファイルのデーモンに正常終了を要求します。

cli-cmd-tui = ダウンロード、リンク、キュー、ライブラリ、設定、自動化を操作できる対話型の端末画面を開きます。

cli-arg-id = 確認または変更するレコードの UUID。

cli-arg-batch = 確認したバッチの UUID。

cli-arg-revision = 確認したレコードのリビジョン。競合した場合は現在のリビジョンを再取得してください。

cli-arg-name = クライアントに表示する名前。

cli-arg-directory = 新しく受け付けるジョブの保存先ディレクトリ。

cli-arg-queue = 割り当て先のキューの UUID。

cli-arg-links-create-inherit-directory = バッチを準備する時点でキューの保存先ディレクトリを使い、継承する設定を確定します。

cli-arg-links-queue-inherit-directory = 編集済みの行も含め、保留中のすべての行のディレクトリを変更します。ファイル名は保持します。

cli-arg-inputs = リンクを含む UTF-8 ファイルのパス。標準入力から読み込む場合は - だけを指定します。

cli-arg-output = 保存先ファイルのパス。

cli-arg-url = リソースの HTTP または HTTPS URL。

cli-arg-urls = 同じ内容を提供することを検証できる転送元の URL。最大 4 件。

cli-arg-inherit-name = このファイル名で、継承したディレクトリに保存します。

cli-arg-options-reset-mode = 現在のプロファイルの転送モードを再適用します。

cli-arg-options-reset-streams = 現在のプロファイルのストリーム数の上限を再適用します。

cli-arg-options-reset-rate = 現在のプロファイルの速度設定を再適用します。

cli-arg-transfer-defaults-set-no-directory = プロファイルの既定のディレクトリを解除します。

cli-arg-jobs-control-action = 選択した項目について確認または適用する操作。

cli-arg-jobs-list-state = ジョブの状態で絞り込みます。

cli-arg-jobs-list-search = 検索する名前または UUID。入力した文字列のまま検索します。最大 256 バイト。

cli-arg-jobs-list-queue = キューの UUID で絞り込みます。省略するとすべてのキューを対象にします。

cli-arg-jobs-list-limit = 1 ページに表示するレコード数の上限。1～32。

cli-arg-jobs-list-cursor = 前のページで取得した JSON カーソル。絞り込み条件、検索文字列、キュー、ページサイズは変えないでください。

cli-arg-row = バッチ内の行 ID。

cli-arg-links-select-value = 行を選択するには yes、選択を解除するには no を指定します。

cli-arg-links-select-rows = 確認した行の ID をコンマで区切って指定します。

cli-arg-links-select-all = 確認したすべての行に選択状態を適用します。

cli-arg-links-submit-hold = 選択したジョブを保存します。転送は開始しません。

cli-arg-links-submit-start = 受け付けたジョブの転送を開始します。

cli-arg-active-jobs = このプロファイルで同時に実行するジョブ数の上限。1～64。初期値は 4 です。

cli-arg-global-streams = このプロファイルで同時に使用するストリーム数の上限。

cli-arg-host-streams = ホストごとに同時に使用するストリーム数の上限。

cli-arg-volume-writers = ボリュームごとに同時に書き込めるライター数の上限。

cli-arg-global-rate = 全体のデータ転送速度の上限（バイト/秒）。0 を指定すると解除します。

cli-arg-host-rate = ホストごとのデータ転送速度の上限（バイト/秒）。0 を指定すると解除します。

cli-arg-job-json-bytes = シリアライズしたジョブに割り当てる容量の上限（バイト）。

cli-arg-metadata-bytes = 補助メタデータに割り当てる容量の上限（バイト）。

cli-arg-ledger-bytes = 永続化済みの範囲を記録する台帳に割り当てる容量の上限（バイト）。

cli-arg-event-bytes = 保持するイベントに割り当てる容量の上限（バイト）。

cli-arg-events-after = 最後に処理したイベントのシーケンス番号。

cli-arg-events-format = イベントの出力形式。ndjson を指定します。

cli-arg-events-once = 一度だけ読み取って終了します。

cli-arg-tui-ascii = ASCII の文字とラベルを使います。

cli-arg-tui-screen-reader = スクリーンリーダーで操作するとき、メイン画面を切り替えるたびに画面全体を再描画します。

cli-shell-usage = 使用法:

cli-shell-commands = コマンド

cli-shell-arguments = 引数

cli-shell-options = オプション

cli-shell-help = ヘルプを表示します。

cli-shell-version = バージョンを表示します。

cli-shell-help-command = 指定したコマンドのヘルプを表示します。

cli-shell-default = [既定値: { $values }]

cli-shell-choices = [指定可能な値: { $values }]

cli-cmd-browser-plan = このプロファイルでのホスト登録内容をプレビューします。

cli-cmd-browser-apply = プレビューで取得したダイジェストと一致することを条件に、ホストを登録します。

cli-cmd-browser-review-removal = このプロファイルから削除する予定のインストールの識別情報を確認します。

cli-cmd-browser-remove = 確認した UUID に一致するユーザー単位のインストールを削除します。

cli-arg-intake = ブラウザーからのダウンロードに使う既存ディレクトリの絶対パス。

cli-arg-browser-apply-plan = この設定で browser plan が返した SHA-256 ダイジェスト。

cli-arg-installation-id = このプロファイルで browser review-removal が返した UUID。

cli-input-preview-inherit = プレビューを確認してフィールドを継承するには options apply/reset を使ってください。
cli-input-choose-destination = 保存先を明示するか、継承する名前を指定してください。
cli-input-queue-required = フィールドを継承するには --queue を指定してください。
cli-input-output-required = --output を指定してください。
cli-input-runtime = クライアントの実行環境を起動できません。
cli-input-destination-file = 保存先のファイルを指定してください。
cli-input-current-directory = 現在のディレクトリを特定できません。
cli-input-hash = SHA-256 が無効です。
cli-input-resource-unavailable = リソースを利用できません。
cli-input-changed-resource = HTTP リソースまたは期待される SHA-256 が変更されました。解決結果をもう一度確認してください。
cli-input-changed-preview = プレビューが変更されました。新しい探索結果を確認してください。
cli-input-selection-index = 選択が無効です。1 から始まる正の番号を指定してください。
cli-input-duplicate-index = 選択が重複しています。各番号は一度だけ指定してください。
cli-input-unknown-index = 不明な番号です。現在のプレビューにある番号を選んでください。

cli-parse-unknown-option = 認識できない引数です。

cli-parse-unknown-command = 認識できないサブコマンドです。

cli-parse-command-required = サブコマンドを選んでください。

cli-parse-required = 必須の引数を指定してください。

cli-parse-conflict = これらの引数は同時に使用できません。

cli-parse-value = この引数の値と指定した個数を確認してください。

cli-parse-suggestion = { $option } のことですか？

cli-parse-help = このコマンドに --help を付けると、オプションと指定できる値を確認できます。

cli-cmd-appearance = プロファイルの一覧の表示密度と終了時の確認設定を表示または変更します。
cli-arg-appearance-compact = デスクトップと端末で一覧をコンパクトに表示します。
cli-arg-appearance-confirm-exit = 転送中に閉じるときに確認する。
cli-appearance-conflict = 別のクライアントが設定を変更しました。現在の値を確認してから再度保存してください。
cli-appearance-toggle = Tab 選択   Enter / Space 切り替え
