downloads-link-archive-file = ファイルの直接リンクを貼り付けるか、「リンク」でコレクションからファイルを選択してください。
downloads-link-gofile = GoFile でファイルの直接ダウンロードリンクをコピーし、ここに貼り付けてください。
downloads-link-onefichier = 1fichier で待ち時間または認証が終わったら、ダウンロードリンクを貼り付けてください。
downloads-gui-other = その他のオプション
downloads-link-invalid = ファイルの完全なリンクを貼り付けてください。
downloads-link-single = パスワードのない単一ファイルの公開リンクを使用してください。
downloads-link-mega-key = # の後のキーを含む MEGA リンク全体をコピーしてください。
downloads-link-private = ブラウザーでリンクを開き、ログインせずにダウンロードできるか確認してください。
downloads-link-quota = サイトのダウンロード制限に達しました。後でもう一度お試しください。
downloads-link-temporary = MEGA を利用できません。後でもう一度お試しください。
downloads-link-integrity = ファイルが MEGA リンクと一致しません。リンクを確認して再度ダウンロードしてください。
## Downloads. Missing translations use the English catalog.

downloads-section-downloads = ダウンロード

downloads-section-links = リンク

downloads-section-queues = キュー

downloads-section-automations = 自動化

downloads-section-settings = 設定

downloads-section-library = ライブラリ

downloads-state-held = キューに保存済み

downloads-state-queued = 待機中

downloads-state-transferring = ダウンロード中

downloads-state-pausing = 一時停止処理中

downloads-state-paused = 一時停止中

downloads-state-cancelling = キャンセル中

downloads-state-finalizing = 完了処理中

downloads-state-completed = 完了

downloads-state-cancelled = キャンセル済み

downloads-state-failed = 失敗

downloads-state-interrupted = 中断

downloads-control-start = 開始

downloads-control-pause = 一時停止

downloads-control-resume = 再開

downloads-control-retry = 再試行

downloads-control-cancel = キャンセル

downloads-control-renew-source = 取得元を更新

downloads-control-replace-source = 取得元を置換

downloads-control-set-policy = ポリシーを適用

downloads-control-set-mirrors = ミラーを適用

downloads-control-set-job-queue = キューを割り当て

downloads-control-apply-job-options = オプションを適用

downloads-phase-awaiting-ack = 受付確認待ち

downloads-phase-awaiting-barrier = 永続化の完了待ち

downloads-phase-indeterminate = 結果が未確定です。現在の状態を確認してください

downloads-phase-settled = 確認済みの状態

downloads-phase-rejected = リクエストが拒否されました

downloads-phase-reconciled = 現在の状態を確認しました。元のリクエストが受け付けられたかは不明です

downloads-mode-auto = 自動

downloads-mode-sequential = 逐次

downloads-mode-manual = 手動

downloads-verification-not-requested = 外部の参照値なし

downloads-verification-pending = SHA-256 の照合待ち

downloads-verification-matched = 指定された参照値と一致

downloads-verification-mismatch = 指定された参照値と不一致

downloads-reason-abbreviated = 表示用の測定詳細を短縮しました。非公開の記録は保持しています

downloads-reason-sequential = 開始時または逐次転送のため 1 ストリーム

downloads-reason-measuring = ストリームを増やす前に測定中

downloads-reason-exploring = ストリームを増やして試行中。実測で改善した場合のみ維持します

downloads-reason-gain-confirmed = ストリーム増加後、2 回の測定区間で改善しました

downloads-reason-no-gain = 実測で改善がなかったためストリーム数を減らしました

downloads-reason-errors = 転送エラーのためストリーム数を減らしました

downloads-reason-disk = 書き込みとチェックポイントの完了待ち

downloads-reason-writer-observed = 書き込み待ちを検出し、継続するか確認中

downloads-reason-rate = 利用可能な速度枠またはサーバーの制限解除を待機中

downloads-reason-resource = 共有リソースの上限を適用中

downloads-reason-remaining = 残りのデータが少ないためストリームを増やしません

downloads-reason-manual = 設定した上限を使用。共有上限も適用されます

downloads-reason-cooling = 次の試行まで待機中

downloads-reason-unknown = 測定値が不足しています

downloads-resume-held = キューに保存しました。開始操作を待っています。サーバーへの接続とファイルの作成はまだ行っていません。

downloads-resume-candidate = 再開候補があります。受信済みのデータを再利用する前に、ファイルとサーバー側の版を確認します。

downloads-resume-unavailable = 再開に使えるチェックポイントはありません。先頭からやり直すには明示的な操作が必要です。

downloads-error-technical = 技術情報（一部省略される場合があります）：{ $detail }。再度操作する前に状態を確認してください。

downloads-cli-field = { $label }: { $value }

downloads-cli-row = { $id }  { $state }  { $received } / { $total }  { $name }

downloads-cli-unknown = 不明

downloads-cli-unlimited = 無制限

downloads-cli-queue-priority = キューと優先度

downloads-cli-applied-policy = 適用中のポリシー

downloads-cli-applied-directory = 適用先ディレクトリ

downloads-cli-destination = 保存先

downloads-cli-origin = 取得元

downloads-cli-durable-bytes = ディスクに保存済みのバイト数

downloads-cli-generation = 世代

downloads-cli-policy = モード: { $mode } · ストリーム数の上限: { $streams } · ジョブの速度上限: { $rate }

downloads-cli-metrics = 有効速度: { $rate } · 使用中のストリーム: { $streams } · 残り時間: { $eta }

downloads-cli-engine-decision = エンジンの判断

downloads-cli-mirrors = ミラー（先頭から再開、SHA-256 の参照値は保持）

downloads-cli-verification = 検証

downloads-cli-reference = 指定した SHA-256 の参照値

downloads-cli-calculated = 計算した SHA-256

downloads-cli-fingerprint-only = ローカルで計算したフィンガープリント。参照値との照合は行っていません。

downloads-cli-no-authenticity = 一致は指定した参照値と同じであることを示します。発行元の真正性は保証されません。

downloads-error-conflict = 前回の読み取り後にジョブが変更されました。新しい要求を送る前に詳細を更新し、操作内容を確認してください。コード：{ $code }。

downloads-error-state = 現在の状態ではこの操作を実行できません。詳細を更新し、結果が判明するまで元の要求を保持してください。コード：{ $code }。

downloads-error-not-found = この記録は利用できなくなりました。カタログを更新してください。この結果によってダウンロードが作成または再開されることはありません。コード：{ $code }。

downloads-error-resume = 安全に再開できるか、まだ確認できません。最初からやり直すか決める前に、状態とディスクに保存済みの範囲を確認してください。コード：{ $code }。

downloads-error-integrity = 整合性検証で不一致が見つかりました。データを保持し、再開または最初からやり直す前にファイルと参照値を確認してください。コード：{ $code }。

downloads-error-resource-unavailable = サーバーにファイルがありません。元のリンクを確認し、「リンクを変更」で代わりのリンクを指定してください。コード：{ $code }。

downloads-error-network = 転送を継続できませんでした。再試行の前に接続と確定済みの状態を確認してください。画面の進捗だけではディスクに保存済みのバイト数を確認できません。コード：{ $code }。

downloads-error-destination = 保存先のファイルが既に存在するため上書きしません。続行する前に別の保存先を選ぶか、既存のファイルを確認してください。コード：{ $code }。

downloads-error-storage = ストレージ操作の結果を確認できませんでした。デーモンを再起動して状態を照合し、再開する前にディスクとアクセス権を確認してください。コード：{ $code }。

downloads-cli-schedule-review = スケジュールの確認が必要なため新規受付を停止しています。schedule get または schedule disable を使ってください。手動のプロファイル制御は有効な場合があります。

downloads-cli-control-view = 制御画面の常駐ジョブ / 全記録: { $resident } / { $total } · 実行中: { $active }

downloads-cli-resident-only = この一覧には常駐ジョブのみ表示します。全カタログを見るには liquid jobs list を使ってください。

downloads-cli-empty = ダウンロードはありません。liquid add または liquid tui を使用してください。

downloads-cli-accepted = 操作を受け付けました。

downloads-cli-all = すべて

downloads-cli-catalog = カタログ: { $shown } / { $total } · 状態: { $filter } · キュー: { $queue }

downloads-cli-catalog-row = { $id }  r{ $revision }  { $state }  { $name }

downloads-cli-search = 文字列をそのまま検索

downloads-cli-older = 古い順

downloads-cli-newer = 新しい順

downloads-cli-help-add = プロファイルのデーモンに HTTP/HTTPS ダウンロードを追加します。

downloads-cli-help-list = 常駐ジョブと制御状態を表示します。全カタログは jobs list で参照できます。

downloads-cli-help-inspect = UUID でジョブの詳細と確定した状態を取得します。

downloads-cli-help-start = キューに保存した項目を明示的に開始します。

downloads-cli-help-pause = 一時停止と書き込み完了を要求します。受領通知だけでは一時停止は確定しません。

downloads-cli-help-resume = ファイルとサーバー側の状態を再検証してから再開するよう要求します。

downloads-cli-help-retry = 明示的に先頭からやり直します。

downloads-cli-help-cancel = 状態に応じてデータを保持し、ジョブをキャンセルします。

downloads-cli-help-jobs = カタログをページ単位で閲覧し、指定したリビジョンのダウンロードに対する操作を確認します。

downloads-cli-help-jobs-list = 絞り込み、検索、カーソルを使い、1 ページにつき最大 32 件のジョブを取得します。

downloads-tui-waiting-for-daemon-confirmation = デーモンの確認待ちです。

downloads-tui-waiting-for-the-write-barrier-no-final = 書き込み完了を待っています。最終状態はまだ確定していません。

downloads-tui-result-indeterminate-f5-inspects-the-same-uuid = 結果が不明です。F5 で同じ UUID の状態を確認してください。まだ操作を繰り返さないでください。

downloads-tui-current-state-inspected-the-original-acceptance-is = 現在の状態を確認しました。元の要求が受け付けられたかは確認できません。

downloads-tui-add-download = ダウンロードを追加

downloads-tui-details = 詳細

downloads-tui-recovering-inspection-is-available-wait-before-changing = 復旧中です。詳細の確認は可能です。ジョブを変更する前にお待ちください。

downloads-tui-waiting-for-confirmation = 確認待ち…

downloads-tui-pausing-saving-pending-writes = 一時停止中: 保留中の書き込みを保存しています…

downloads-tui-s-start = s 開始

downloads-tui-p-pause = p 一時停止

downloads-tui-r-resume = r 再開

downloads-tui-r-restart = R 最初からやり直す

downloads-tui-u-change-link = u リンクを変更

downloads-tui-o-o-policy = o/O ポリシー

downloads-tui-v-queue = v キュー

downloads-tui-m-mirrors = m ミラー

downloads-tui-c-cancel = c キャンセル

downloads-tui-the-profile-is-recovering-keep-the-draft = プロファイルを復旧中です。下書きを保持してお待ちください。記録の確認は引き続き可能です。

downloads-tui-the-record-is-retired-keep-the-draft = この記録は削除済みです。下書きを保持し、ライブラリで受領記録を確認してください。

downloads-tui-record-continuity-was-lost-inspect-this-uuid = 記録の連続性を確認できません。変更を適用する前にこの UUID の状態を確認してください。

downloads-tui-inspect-the-pending-action-s-result-first = 先に保留中の操作の結果を確認してください。

downloads-tui-pause-the-job-to-edit-it-mirrors = 編集するにはジョブを一時停止してください。ミラーには照合用の SHA-256 が必要です。

downloads-tui-cancellation-is-unavailable-in-this-state = 現在の状態ではキャンセルできません。

downloads-tui-pause-or-stop-the-job-before-changing = リンクを変更する前にジョブを一時停止するか停止してください。

downloads-tui-no-candidate-checkpoint-r-can-restart-from = 再開候補のチェックポイントはありません。状態が許せば R で先頭からやり直せます。

downloads-tui-action-unavailable-in-this-state-wait-for = 現在の状態では操作できません。確認を待つか、詳細を確認してください。

downloads-tui-liquid-resize-to-at-least-40x14-q = Liquid
    40×14 以上にサイズを変更してください。
    q: クライアントを閉じる

downloads-tui-filter-queues = キューで絞り込み

downloads-tui-apply-options = オプションを適用

downloads-tui-queue-and-options = キューとオプション

downloads-tui-add-download-2 = ダウンロードを追加

downloads-tui-help = ヘルプ

downloads-tui-connected = 接続済み

downloads-tui-connecting = 接続中...

downloads-tui-cancel-this-download = このダウンロードをキャンセルしますか？

downloads-tui-the-transfer-will-stop-the-partial-file = 転送を停止します。部分ファイルは保持します。

downloads-tui-c-confirm-cancellation-esc-back = c  キャンセルを確定     Esc  戻る

downloads-tui-restart-from-zero = 先頭からやり直しますか？

downloads-tui-the-previous-partial-file-is-kept = 以前の部分ファイルは保持します。

downloads-tui-r-confirm-restart-esc-back = R 再開始を確定  Esc 戻る

downloads-tui-downloads-will-continue-in-the-daemon = 転送はバックグラウンドで続きます。

downloads-tui-q-enter-close-client-esc-back = q / Enter  クライアントを閉じる     Esc  戻る

downloads-tui-f7-automations-weekly-schedule = F7          自動化: 週間スケジュール

downloads-tui-f6-manual-profile-control-in-downloads = F6          ダウンロード画面でプロファイルを手動制御

downloads-tui-a-add-an-http-https-download = a           HTTP/HTTPS ダウンロードを追加

downloads-tui-settings-keeps-the-current-form = ,           設定（現在のフォームを保持）

downloads-tui-literal-name-uuid-search-enter-applies = /           名前・UUID の文字列検索。Enter で適用

downloads-tui-t-state-f-queue-newer-older-f5 = t 状態  f キュー  [ 新しい順へ  ] 古い順へ  F5 先頭ページ

downloads-tui-up-down-select-pageup-pagedown-scroll = ↑/↓         選択  PageUp/PageDown スクロール

downloads-tui-enter-inspect-selection = Enter       選択した項目の詳細を表示

downloads-tui-c-cancel-selection-with-confirmation = c           選択項目をキャンセル（要確認）

downloads-tui-s-start-a-job-saved-in-queue = s           キューに保存したジョブを開始

downloads-tui-p-pause-and-save-pending-writes = p           一時停止して保留中の書き込みを保存

downloads-tui-r-resume-after-revalidation = r           再検証して再開

downloads-tui-r-restart-from-zero-confirm = R           先頭からやり直す（確認あり）

downloads-tui-u-change-link-and-restart-confirm = u           リンクを変更して再開始（確認あり）

downloads-tui-o-m-policy-mirrors = o / m       ポリシー / ミラー

downloads-tui-g-shared-profile-limits = g           プロファイルの共有上限

downloads-tui-tab-next-field-in-the-form = Tab         次の入力欄

downloads-tui-ctrl-u-clear-the-field-being-edited = Ctrl+U      編集中の入力欄を消去

downloads-tui-q-ctrl-c-disconnect-without-stopping-jobs = q / Ctrl+C  ジョブを止めずに切断

downloads-tui-esc-enter-back = Esc / Enter 戻る

downloads-tui-selected-uuid-outside-page-enter-inspects = 選択した UUID はこのページの外にあります。Enter で詳細を表示します。

downloads-tui-f5-inspect-this-uuid = F5 この UUID の状態を確認

downloads-tui-awaiting-acknowledgement-durable-barrier = 受付確認または永続化の完了待ち

downloads-tui-q-ctrl-c-close-client = q / Ctrl+C クライアントを閉じる

downloads-tui-n-prepare-new-download-esc-keep-receipt = n 新しいダウンロードを準備
    Esc 受領記録を保持して戻る

downloads-tui-search-type-enter-apply-esc-finish-editing = 検索: 入力  Enter 適用  Esc 編集を終了

downloads-tui-r-confirm-restart-esc-enter-back = R: 再開始を確定  Esc/Enter: 戻る

downloads-tui-c-confirm-cancellation-esc-enter-back = c: キャンセルを確定  Esc/Enter: 戻る

downloads-tui-q-enter-close-client-esc-back-2 = q/Enter: クライアントを閉じる  Esc: 戻る

downloads-tui-esc-enter-back-2 = Esc/Enter: 戻る

downloads-tui-f5-refresh-h-library-esc-back-q = F5 更新  h ライブラリ  Backspace/Esc 戻る  q 終了

downloads-tui-f6-profile-a-add-l-links-b = F6 プロファイル  a 追加  l リンク  b キュー
    h ライブラリ  , 設定  / 検索  g  ?  q

downloads-tui-schedule-review-disable-f7-blocked = スケジュール: F7 で確認/無効化 | 受付停止中

downloads-tui-profile-status-pending-f6 = プロファイル状態の確認待ち | F6

downloads-tui-profile-pausing-f6-barriers = プロファイルを一時停止中 | F6 | 書き込み完了待ち

downloads-tui-profile-paused-f6-queue-waiting = プロファイル一時停止中 | F6 | キューは待機中

downloads-tui-all = すべて

downloads-tui-unavailable = 利用不可

downloads-tui-loading = 読み込み中

downloads-tui-error = エラー

downloads-tui-changed-f5 = 変更あり: F5

downloads-tui-draft-search-enter-applies = 検索語を編集中: Enter で適用

downloads-tui-reading-the-daemon-catalog = ダウンロードを読み込み中…

downloads-tui-f5-retries-no-resident-jobs-does-not = F5 キーで更新します。

downloads-tui-no-rows-in-this-scope = この範囲には項目がありません。

downloads-tui-review-search-state-queue-or-press-f5 = 検索語、状態、キューを確認するか、F5 で先頭ページを表示してください。

downloads-tui-your-next-download-starts-here = ここから新しいダウンロードを始められます。

downloads-tui-press-a-to-enter-a-url-and = a を押して URL と保存先ファイルを入力してください。

downloads-tui-the-same-queue-is-available-on-the = デスクトップでも同じキューを利用できます。

downloads-tui-record-retired-f5-refreshes = 記録は削除済みです。F5 で更新

downloads-tui-wait-review-schedule = 待機中: スケジュールの確認が必要です

downloads-tui-wait-profile-pause = 待機中: プロファイルが一時停止中です

downloads-tui-name = 名前

downloads-tui-state-received = 状態 / 受信量

downloads-tui-state = 状態

downloads-tui-received-total = 受信量 / 合計

downloads-tui-record-retired = 削除済みの記録

downloads-tui-it-contains-no-executable-job-or-file = 実行できるジョブやファイルの場所は含まれていません。

downloads-tui-h-library-f5-inspect-receipt-esc-back = h ライブラリ  F5 受領記録を確認  Backspace/Esc 戻る

downloads-tui-f5-inspects-the-same-uuid-again-esc = F5 で同じ UUID を再確認します。Esc で選択を保持して戻ります。

downloads-tui-unknown = 不明

downloads-tui-saving-pending-writes-before-confirming-the-pause = 一時停止を確定する前に、保留中の書き込みを保存しています。

downloads-tui-calculated-sha-256 = 計算した SHA-256:

downloads-tui-supplied-reference-sha-256 = 指定した SHA-256 参照値:

downloads-tui-a-match-does-not-establish-authenticity = 参照値と一致しても真正性は保証されません。

downloads-tui-local-fingerprint-without-reference-comparison = ローカルのフィンガープリント。参照値との照合は行っていません。

downloads-tui-public-diagnostic-abbreviated-private-record-retained = 表示用の診断情報を短縮しました。非公開の記録は保持しています。

downloads-tui-esc-back = Backspace/Esc: 戻る

downloads-tui-control-status = { $notice } { $kind }: { $phase }.

downloads-tui-control-status-detail = { $status } { $detail }

downloads-tui-recovery-count = 復旧中 { $count } 件

downloads-tui-header-title = Liquid / { $title } { $library }

downloads-tui-header-library = { $key } { $label }

downloads-tui-header-settings = , { $label }

downloads-tui-header-automations = F7 { $label }

downloads-tui-retry-bytes = 受信: { $received } B · 永続化済み: { $durable } B

downloads-tui-filter-all = すべて

downloads-tui-page-newer = 新しい順

downloads-tui-page-older = 古い順

downloads-tui-catalog-scope = { $filter } | { $queue } | { $count }/{ $total } { $status }

downloads-tui-catalog-controls = t 状態  f キュー  [ { $newer }  ] { $older }  F5

downloads-tui-size-unknown = 不明

downloads-tui-byte-counts = { $received } / { $total }

downloads-tui-origin-custom = 個別設定

downloads-tui-origin-global = 全体設定から継承

downloads-tui-origin-global-revision = 全体設定 r{ $revision }

downloads-tui-origin-profile = プロファイル { $id } r{ $revision }

downloads-tui-origin-batch = バッチ { $id } r{ $revision }

downloads-tui-origin-queue = 継承元キュー { $id } r{ $revision }

downloads-tui-origin-mixed = 項目ごとの設定元

downloads-tui-retired-revisions = { $id } r{ $previous } -> r{ $revision }

downloads-tui-loading-record = 記録を読み込み中…

downloads-tui-record-unavailable = この画面では記録を表示できません。

downloads-tui-loading-record-revision = 記録のリビジョンを読み込み中…

downloads-tui-record-observation = 最後に確認した記録のリビジョン

downloads-tui-metrics = { $rate } | ストリーム { $streams } 本 | 残り { $eta }

downloads-tui-job-id = ID: { $id }

downloads-tui-detail-destination = 保存先: { $value }

downloads-tui-detail-source = オリジン: { $value }

downloads-tui-detail-received = 受信済み: { $value }

downloads-tui-detail-durable = 永続化済みバイト数: { $bytes }

downloads-tui-detail-generation = 世代: { $generation }

downloads-tui-priority-low = 低

downloads-tui-priority-normal = 標準

downloads-tui-priority-high = 高

downloads-tui-detail-queue = キューと優先度: { $id } / { $priority }

downloads-tui-detail-policy-origin = 適用したポリシー: { $origin }

downloads-tui-detail-directory-origin = 適用したディレクトリ: { $origin }

downloads-tui-origin-mode = モード: { $origin }

downloads-tui-origin-streams = ストリーム: { $origin }

downloads-tui-origin-rate = 速度: { $origin }

downloads-tui-detail-verification = 検証: { $value }

downloads-tui-public-technical-message = 公開用の技術情報: { $value }

downloads-tui-public-technical-action = 公開用の対処方法: { $value }

downloads-tui-detail-transfer-policy = モード: { $mode } · 上限: { $ceiling }

downloads-tui-rate-unlimited = ジョブ単位の上限なし（共有上限は適用されます）

downloads-tui-detail-rate-cap = ジョブの速度上限: { $rate }

downloads-tui-detail-mirrors = ミラー（先頭から再開始、SHA-256 必須）: { $value }

downloads-gui-all-queues = すべてのキュー

downloads-gui-alternatives = 代替の転送元…

downloads-gui-applied-policy = 適用中のポリシー

downloads-gui-back = 戻る

downloads-gui-cancel-confirm = キャンセルを確定

downloads-gui-cancel-confirm-label = ダウンロードのキャンセルを確定

downloads-gui-cancel-download = ダウンロードをキャンセル

downloads-gui-catalog-draft = 検索欄で Enter キーを押すと変更が反映されます。

downloads-gui-catalog-pending = ダウンロードを更新中…

downloads-gui-catalog-stale = カタログが変更されました。先頭ページから更新してください。検索語と詳細は保持されます。

downloads-gui-change-link = リンクを変更…

downloads-gui-concurrency-label = 同時転送数の判断

downloads-gui-connected = 接続済み

downloads-gui-connected-stale = 接続済み · 状態は最新ではありません

downloads-gui-connecting = 接続中…

downloads-gui-control-barrier = 書き込み完了待ち。最終状態はまだ確定していません

downloads-gui-control-indeterminate = 結果が不明です。再試行する前に現在の状態を確認してください

downloads-gui-control-reconciled = 現在の状態を確認しました。元の要求の受付は未確認です

downloads-gui-destination = 保存先

downloads-gui-destination-origin = 保存先の設定元

downloads-gui-detail-elsewhere = 選択した詳細はこのページの範囲外です。ページを変えてもキャンセルや記録の削除は行いません。

downloads-gui-diagnostic-abbreviated = 表示用の診断情報を短縮しました。非公開の記録は保持しています。

downloads-gui-durable-label = ディスクに永続化済み

downloads-gui-empty-help = 絞り込み条件や検索語を変更して更新するか、上でリンクを追加してください。

downloads-gui-empty-title = 該当するダウンロードはありません

downloads-gui-eta-label = 推定残り時間

downloads-gui-eta-unavailable = 推定できません

downloads-gui-expected-sha256 = 指定した SHA-256 参照値

downloads-gui-field-options = 項目ごとの有効な設定…

downloads-gui-filter-by-queue = キューでダウンロードを絞り込み

downloads-gui-filter-by-state = 状態でダウンロードを絞り込み

downloads-gui-inspect-by-id = UUID で詳細を表示

downloads-gui-inspected-id = 確認した UUID

downloads-gui-inspection-not-observed = この UUID は制御画面の現在の観測にありません。更新して記録を確認してください。非表示だけでは削除されたとは判断できません。

downloads-gui-inspection-unconfirmed = 詳細を確認できませんでした

downloads-gui-list-keyboard = 矢印キーで行を移動し、Space でダウンロードのマークを切り替えます。各行のマークボタンでも選べます。操作を選ぶと内容を確認できます。Enter で概要、S で保存済みジョブを開始、P で一時停止、R で再開、Shift+R で先頭からやり直す画面を開きます。

downloads-gui-loading-help = このプロファイルのキューと履歴を読み込んでいます。

downloads-gui-loading-title = ダウンロードを読み込み中

downloads-gui-local-sha256 = ローカルの SHA-256 フィンガープリント

downloads-gui-lookup-label = 記録の照会

downloads-gui-lookup-pending = 選択した UUID を照会中です。応答が届くまで前の詳細を表示します。

downloads-gui-mirrors-empty = 代替の転送元は未設定です

downloads-gui-mirrors-label = 代替の転送元

downloads-gui-newer = 新しい順

downloads-gui-older = 古い順

downloads-gui-operation-busy = 現在の操作が確定してから次の要求を送ってください。

downloads-gui-options = オプション…

downloads-gui-origin = 取得元

downloads-gui-overview = 概要

downloads-gui-overview-accessible = ダウンロードの概要

downloads-gui-pausing = 一時停止処理中…

downloads-gui-payload-cap-label = データ転送速度の上限

downloads-gui-payload-unlimited = ジョブ単位の上限なし

downloads-gui-queue-options = キューと優先度…

downloads-gui-queue-priority-label = キュー / 優先度

downloads-gui-queue-unavailable = キューを利用できません

downloads-gui-received = 受信済み

downloads-gui-recovery-cancelled = ダウンロードはキャンセル済みです。先頭からやり直しても以前の一時ファイルは保持されます。

downloads-gui-recovery-held = キューに保存しました。「開始」を選ぶまでダウンロードは始まりません。設定の編集やキャンセルが可能です。

downloads-gui-recovery-mismatch = フィンガープリントが参照値と一致しません。一時ファイルは保持され、公開されていません。再度ダウンロードする前に参照値を確認してください。

downloads-gui-recovery-pausing = 一時停止する前に、保留中の書き込みを保存しています。

downloads-gui-recovery-resumable = 保存済みデータを再利用できる可能性があります。再開時にファイルとサーバーの状態を再確認します。

downloads-gui-recovery-unavailable = 有効な再開用チェックポイントがありません。以前の一時ファイルを保持して先頭からやり直せます。

downloads-gui-refresh = 更新

downloads-gui-refresh-first = 先頭ページを更新

downloads-gui-resources = リソース

downloads-gui-resources-accessible = プロファイルの上限と論理ストレージ使用量

downloads-gui-restart = 最初からやり直す…

downloads-gui-restart-confirm = やり直しを確認

downloads-gui-restart-confirm-label = 先頭からの再開始を確定

downloads-gui-retired-label = 記録は削除済みです

downloads-gui-retired-record = 削除済みの記録

downloads-gui-retry-stale = ジョブの状態が変わったか接続が切れました。再開始する前に状態を確認してください。

downloads-gui-search = 検索

downloads-gui-search-accessible = 名前または UUID で検索。Enter で適用

downloads-gui-sections = セクション

downloads-gui-settings-shortcut = 設定、Ctrl+コンマ

downloads-gui-status = 状態

downloads-gui-record-inspected = 記録を確認済み · リビジョン { $revision }

downloads-gui-streams-label = 使用中のストリーム / 上限

downloads-gui-switch-language = 言語を変更

downloads-gui-throughput-label = 有効転送速度

downloads-gui-transfer-mode = 転送モード

downloads-gui-unread-help = ローカルサービスへの接続を確認し、一覧を更新してください。

downloads-gui-unread-title = ダウンロードを表示できません

downloads-gui-verification-label = 照合

downloads-gui-your-downloads = ダウンロード一覧

downloads-gui-inspect-current = 現在の状態を確認

downloads-gui-job-operation = ジョブの操作

downloads-gui-keyboard-help = Ctrl+N 追加 · Ctrl+F 検索 · ↑↓ 選択 · Enter 詳細 · Ctrl+PageUp/PageDown 新しい/古いページ · Ctrl+R 先頭ページ · S 開始 · P 一時停止 · R 再開。画面を閉じてもダウンロードは続きます。

downloads-gui-pending-configuration = 設定の確定を待っています。編集した項目は保持されます。

downloads-gui-pending-links = リンクバッチの確定を待っています。バッチの項目と、このダウンロードの下書きは保持されます。

downloads-gui-pending-resources = リソース設定の確定を待っています。編集した項目は保持されます。

downloads-gui-reconnect = 再接続

downloads-gui-reconnected-catalog = 再接続しました。カタログを更新してください。ページと検索語は保持されています。

downloads-gui-reconnected-detail = 再接続しました。この UUID の詳細を再確認してください。最後に確認した状態は保持されています。

downloads-gui-actions-aria = 操作: { $name }

downloads-gui-cancel-description = キャンセル: { $name }。ダウンロードを停止します。部分ファイルと完了済みファイルは保持します。

downloads-gui-close = 閉じる

downloads-gui-control-error = { $summary }. { $error }

downloads-gui-control-observed-job = { $summary } · { $state } r{ $revision }

downloads-gui-control-observed-retired = { $summary } · 記録は削除済み r{ $revision }

downloads-gui-control-summary = { $kind } · { $id } · { $status }

downloads-gui-empty-aria = { $title }. { $help }

downloads-gui-eta = ~{ $duration }

downloads-gui-filter-all = すべて

downloads-gui-filter-state = 状態: { $state }

downloads-gui-inspection-error = { $detail } ダウンロードを開始せずに再試行するには、この記録を更新してください。

downloads-gui-job-id = ID { $id }

downloads-gui-origin-batch = バッチ { $id } r{ $revision }

downloads-gui-origin-custom = 個別設定

downloads-gui-origin-global = 全体設定から継承

downloads-gui-origin-global-revision = 全体設定 r{ $revision }

downloads-gui-origin-mixed = 項目ごとの設定元

downloads-gui-origin-profile = プロファイル { $id } r{ $revision }

downloads-gui-origin-queue = キュー { $id } r{ $revision } から継承

downloads-gui-payload-cap = { $rate } バイト/秒

downloads-gui-policy-origins = モード: { $mode } · ストリーム: { $streams } · 速度: { $rate }

downloads-gui-priority-high = 高

downloads-gui-priority-low = 低

downloads-gui-priority-normal = 標準

downloads-gui-problem-technical = 元の診断メッセージの抜粋（未翻訳）: { $message } · 元の対処方法: { $action }

downloads-gui-profile-summary = プロファイル: { $profile } · 実行中: { $active }

downloads-gui-progress = { $received } / { $total }

downloads-gui-progress-unknown = { $received } / 不明

downloads-gui-queue-priority = { $queue } · { $priority }

downloads-gui-recovering = 保留中のジョブを復旧中: { $pending }。復旧が完了するまでダウンロードの変更はお待ちください。

downloads-gui-retired-detail = 削除済みの記録 · { $id } · r{ $previous } → r{ $revision } · 受領番号 { $sequence }。保留中の操作が完了するとライブラリで受領記録を開きます。実行可能なジョブはありません。

downloads-gui-retry-description = 再開始: { $name }。先頭からダウンロードします。以前の一時ファイルは別に保持します。受信済み: { $received } · ディスクに永続化済み: { $durable }。

downloads-gui-row-retired = 記録 { $id } は削除済みです。受領記録を確認するかカタログを更新してください。

downloads-gui-row-summary = { $name }, { $state }

downloads-gui-scope-all = 結果: { $filter }

downloads-gui-scope-queue = 結果: { $filter } · キュー { $queue }

downloads-gui-scope-queue-search = 結果: { $filter } · キュー { $queue } · 検索: { $search }

downloads-gui-scope-search = 結果: { $filter } · 検索: { $search }

downloads-gui-search-placeholder = 名前または UUID で検索

downloads-gui-shown = 表示件数: { $shown } / { $total }

downloads-gui-stream-count = { $active } / { $max }

downloads-units-size = { $amount } { $unit }

downloads-units-rate = { $amount } { $unit }/秒

downloads-units-seconds = { $seconds } 秒

downloads-units-minutes = { $minutes } 分 { $seconds } 秒

downloads-units-hours = { $hours } 時間 { $minutes } 分 { $seconds } 秒

downloads-gui-keyboard-settings = Tab で転送、プロファイル、リソース、ブラウザー連携を移動します。Ctrl+コンマで設定を開きます。

downloads-gui-keyboard-library = Ctrl+F 検索 · ↑↓ 選択 · Enter 詳細 · Esc 戻る。ファイルや保存場所は明示的に選ぶと開きます。記録を削除してもファイルは保持されます。

downloads-gui-keyboard-schedule = Tab で曜日、時刻、タイムゾーン、操作を移動します。Ctrl+Enter で無効のまま保存、Ctrl+Shift+P でプレビューを要求、F5 で入力を保持して状態とリビジョンを更新、Esc で下書きを保持して戻ります。無効にしても再開しません。

downloads-gui-keyboard-queues = Ctrl+Shift+Q キュー · Tab 操作間を移動 · Esc 戻る。優先度は受付順の配分に使われ、帯域は変えません。閉じてもデーモンは動作を続けます。

downloads-gui-keyboard-links = Ctrl+Shift+N リンク · Ctrl+O ファイル取り込み · Ctrl+Enter 確認 · Space 対象に含める · Enter 編集 · Esc 戻る。取り込みや貼り付けだけではダウンロードは始まりません。

downloads-gui-compact-exact = { $compact } ({ $exact })

downloads-cli-wait-detached = クライアントは切断されました。ジョブはデーモンに保持されています。

downloads-cli-wait-timeout = 待ち時間を超過しました。ジョブはデーモンに保持されています。

completion-cli-about = シェル補完スクリプトを標準出力に書き出します。生成時にインストールやデーモンの起動は行いません。

completion-cli-shell = スクリプトを読み込むシェル。

completion-cli-script-only = 補完用の出力はシェルスクリプトです。生成するには --json を省略してください。

completion-cli-write-failed = シェル補完スクリプトを書き出せません

completion-cli-no-directory-match = 一致するディレクトリがありません

downloads-help-root = Liquid — ローカルのデーモンでダウンロードを管理

downloads-help-exits = TUI を閉じたり --wait を中断したりすると、クライアントは切断されますがジョブは保持されます。終了コード: 0 成功、1 失敗、2 引数、3 要対応、4 デーモン/プロトコル、5 タイムアウト。

downloads-help-url = HTTP/HTTPS の転送元 URL。

downloads-help-output = 保存先ファイルのパス。既存ファイルは上書きしません。

downloads-help-queue = キューの UUID。省略した項目は設定を継承します。

downloads-help-queue-revision = 初回受付時のキューのリビジョン。省略すると、再試行との整合性を確認するためにリビジョンを取得します。

downloads-help-filename = 継承するディレクトリ内のファイル名。パスは指定しないでください。

downloads-help-sha = 照合用の SHA-256（16 進数 64 桁）。公開前に一致を確認します。

downloads-help-hold = 開始せずに保存します。ダウンロードを始めるには liquid start UUID を実行してください。

downloads-help-wait = 結果を待ちます。一時停止時の終了コードは 3 です。Ctrl+C は接続のみを切断します。

downloads-help-timeout = --wait の待ち時間は 1～31536000 秒です。タイムアウト後もダウンロードは続きます。

downloads-help-inherit-mode = 転送モードを継承します。

downloads-help-inherit-streams = ストリーム数の上限を継承します。

downloads-help-inherit-rate = 速度上限を継承します。--rate 0 でジョブ固有の上限を解除します。

downloads-help-filter-scope = 一覧を絞り込みます。ジョブは変更しません。

downloads-help-filter-missing = 利用不可: { $id }

downloads-error-rate-scope-capacity = 速度制限が使用中か、転送可能量の回復を待っています。しばらく待ち、再試行する前にジョブの状態を確認してください。コード：{ $code }。

downloads-error-rate-scope-in-use = このジョブの別の転送が速度制限を使用しています。その転送が終わるまで待ち、状態を更新してください。コード：{ $code }。

downloads-reason-queue-wait = ストリームがキューの速度枠を待っています。

downloads-reason-budget-wait = ストリームがローカルの速度枠を待っています。

downloads-cli-signal-unavailable = 割り込みを監視できませんでした。デーモンは動作を続けます。

downloads-selection-mark = マーク

downloads-selection-marked-row = マーク済み · { $row }

downloads-selection-unmark = マークを外す

downloads-selection-review = 選択内容を確認

downloads-selection-apply = 適用

downloads-selection-clear = 選択を解除

downloads-selection-back = 送信せずに戻る

downloads-selection-close = 閉じる

downloads-selection-notice = 一覧上のリビジョンのみが対象です。結果はダウンロードごとに返されます。一時停止が受け付けられてもディスク書き込みは完了待ちの場合があります。

downloads-selection-waiting = デーモンの受領通知を待っています。

downloads-selection-unconfirmed = 結果が確定していません。次の操作を決める前にマークした各 UUID を確認してください。この画面をクリアしてもコマンドのキャンセルや再送は行いません。

downloads-selection-result-title = 選択項目の結果

downloads-selection-operation = { $action } · リクエスト { $request }

downloads-selection-scope = 選択したダウンロード数：{ $count }

downloads-selection-target = { $id } · リビジョン { $revision }

downloads-selection-accepted = { $target } · 受付済み: { $state }、リビジョン { $revision }

downloads-selection-invalid = [{ $code }] 異なる UUID を 1～32 件選び、それぞれに確認済みの正のリビジョンを指定してください。

downloads-selection-full = [{ $code }] 32 件すべて選択済みです。別の項目をマークする前に、いずれかのマークを外してください。

downloads-selection-duplicate = [{ $code }] 同じ UUID が 2 回あります。各 UUID は 1 回だけ指定してください。

downloads-selection-uncertain-error = [{ $code }] 結果が未確定です。別の操作を決める前にこの UUID の状態を確認してください。

downloads-selection-not-attempted = [{ $code }] 先行する操作の結果が未確定のため、このダウンロードには操作を適用していません。

downloads-selection-tui-hint = Space マーク   M 確認

downloads-selection-tui-review-keys = ←/→ 操作   ↑/↓ スクロール   Enter 確認   X クリア   Esc 戻る

downloads-selection-tui-confirm-keys = Y 適用   Esc 戻る

downloads-selection-tui-read-keys = ↑/↓ スクロール   X クリア   Esc 戻る

downloads-selection-tui-pending-keys = ↑/↓ スクロール   Esc 戻る

downloads-selection-tui-offline = 再接続してプロファイルの復旧を待ってから送信してください。

downloads-selection-tui-empty = マークしたダウンロードはありません。戻って各行で Space を押してマークしてください。

downloads-selection-cli-help = 指定したリビジョンのジョブに対する操作を確認します。--apply を指定するまで送信しません。

downloads-selection-cli-targets = 処理順に並べた、重複のない UUID@REV を 1～32 件。

downloads-selection-cli-apply = 確認したリビジョンだけを一度送信します。行ごとに失敗する場合があります。

downloads-selection-cli-preview = ローカルでの確認です。送信するには同じ引数に --apply を付けて再実行してください。

downloads-gui-start-title = 最初のダウンロード

downloads-gui-start-caption = ここにリンクをドロップするか、URL を貼り付けてください。

downloads-gui-paste = リンクを貼り付け

downloads-gui-keys = キーボードショートカット

downloads-gui-active = 実行中

downloads-gui-activity = アクティビティ

downloads-gui-files = ファイル

downloads-gui-origins = ソース

downloads-gui-job-options = オプション

downloads-gui-all-actions = 操作を検索

downloads-gui-clear-search = フィルターを解除

downloads-gui-global-speed = 合計速度

downloads-gui-protocols = その他のプロトコル

downloads-gui-close-notice = このウィンドウを閉じても転送は続きます。
