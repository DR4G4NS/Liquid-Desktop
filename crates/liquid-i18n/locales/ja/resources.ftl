## Resources. Missing translations use the English catalog.

resources-common-conflict = 別のクライアントがリソース設定を変更しました。保存前に現在値と比較してリビジョンを更新してください。下書きは保持されています。コード: { $code }

resources-common-invalid-limits = ジョブ数、ストリーム数、ボリューム別ライター数は 1～64、速度は最大 1 TiB/s または個別上限なしです。保存前に入力を修正してください。コード: { $code }

resources-common-invalid-quotas = 論理容量の上限はそれぞれ 65536 バイト～1 TiB で指定してください。上限を下げても既存の予約容量とファイルは保持されます。コード: { $code }

resources-common-quota-exceeded = 論理容量の上限により操作できません。使用量と予約容量を確認し、上限を増やすか、ファイルを保持して記録を明示的に削除してください。コード: { $code }

resources-common-revision = リビジョン: { $value }

resources-common-active = 実行中のジョブ: { $value }

resources-common-global-streams = 全体のストリーム数: { $value }

resources-common-host-streams = ホスト別ストリーム数: { $value }

resources-common-writers = ボリューム別ライター数: { $value }

resources-common-global-rate = 全体の速度: { $value }

resources-common-host-rate = ホスト別の速度: { $value }

resources-common-quota-revision = 割り当て上限のリビジョン: { $value }

resources-common-job-json = ジョブ JSON: { $value } B

resources-common-metadata = メタデータ: { $value } B

resources-common-ledger = 台帳: { $value } B

resources-common-events = イベント: { $value } B

resources-home-title = プロファイル設定

resources-home-scope = デスクトップと端末で共有する設定です。画面を移動しても下書きは保持され、保存すると変更が適用されます。

resources-home-draft = 保存済みの下書き: { $name }

resources-home-resume = 編集を再開

resources-home-discard = このローカル編集を破棄

resources-home-transfer = 転送

resources-home-defaults = 全体の既定値 r{ $revision } · { $mode } · 最大 { $streams } ストリーム

resources-home-transfer-scope = 新しいダウンロードのポリシーとディレクトリです。受付済みのダウンロードとバッチは元の設定を保持します。

resources-home-edit-defaults = 全体の既定値を編集

resources-home-profiles = 転送プロファイル

resources-home-profiles-summary = 保存済みプロファイル: { $count } 件。キューで項目ごとに継承できる、再利用可能な転送設定です。

resources-home-manage-profiles = プロファイルを管理

resources-home-resources = リソース

resources-home-limits = 上限 r{ $revision } · 実行中のジョブ { $jobs } · 全体のストリーム { $streams } · ボリューム別ライター { $writers }

resources-home-resources-scope = ジョブ、ストリーム、ライター、速度の上限と論理ストレージ使用量を確認できます。同時実行数の上限を減らしても進行中の転送は続き、次のジョブが待機します。

resources-home-open-resources = 共有リソースを表示

resources-tui-options-per-field = 項目ごとの設定

resources-tui-profile-limits = プロファイルの上限

resources-tui-mirrors = ミラー

resources-tui-transfer-policy = 転送ポリシー

resources-tui-mode-keep-inherit-value = モード keep/inherit/値

resources-tui-streams-keep-inherit-1-64 = ストリーム数 keep/inherit/1..64

resources-tui-rate-keep-inherit-0 = 速度 keep/inherit/0 以上

resources-tui-mode-inherit-value = モード inherit/値

resources-tui-streams-inherit-1-64 = ストリーム数 inherit/1..64

resources-tui-rate-inherit-0 = 速度 inherit/0 以上

resources-tui-empty = 空欄

resources-tui-supplied = 指定済み

resources-tui-waiting-for-confirmation = 確認待ち…

resources-tui-prepare-ctrl-g-previews = [ 準備 · Ctrl+G でプレビュー ]

resources-tui-apply-list-empty-clears = [ 一覧を適用 · 空欄で消去 ]

resources-tui-apply = [ 適用 ]

resources-tui-refresh-revision-keep-fields = [ リビジョンを更新、入力は保持 ]

resources-tui-discard-edits-reload-observed = [ 編集を破棄し確認済みの値を再読込 ]

resources-tui-up-down-tab-choose-enter-open = ↑/↓/Tab 選択  Enter 開く

resources-tui-transfer-defaults = 転送の既定値

resources-tui-new-downloads-accepted-jobs-keep-their-options = 新しいダウンロード用です。受付済みのジョブは元の設定を保持します。

resources-tui-transfer-profiles = 転送プロファイル

resources-tui-reusable-recipes-selected-by-queues = キューごとに選べる再利用可能な転送設定です。

resources-tui-resources = リソース

resources-tui-shared-limits-and-observed-logical-usage = 共有の上限と計測した論理使用量。

resources-tui-shared-daemon-settings = デーモンの共有設定

resources-tui-individual-metadata-limits = 個別メタデータの上限

resources-tui-incompatible-limits-use-the-same-version = 上限設定に互換性がありません。同じバージョンを使ってください。

resources-tui-per-item-technical-limits-read-only-here = 項目ごとの技術上限です。この画面では表示のみです。

resources-tui-global-byte-quotas-and-reservations-apply-per = 全体のバイト上限と予約容量は、これらとは別にプールごとに適用されます。

resources-tui-storage-quotas = ストレージの割り当て上限

resources-tui-quota-revision = 割り当て上限のリビジョン

resources-tui-over-quota = | 上限超過

resources-tui-used-reserved-committed-quota-in-logical-bytes = 論理バイト単位で、使用量 + 予約容量 = 確保済み容量 / 上限です。

resources-tui-lowering-quotas-preserves-reservations-and-active-downloads = 上限を下げても予約容量と進行中のダウンロードは保持されます。新規受付や容量の増加は待機または拒否される場合があります。

resources-tui-new-acceptance-pre-reserves-up-to-540672 = 新規受付時は JSON 用に最大 540672 B、メタデータ用に最大 65536 B を事前予約します。上限が小さいと受付できない場合があります。

resources-tui-events-are-pruned-by-bytes-and-a = イベントはバイト数と直近 1024 件の範囲で整理され、永続的な予約容量はありません。

resources-tui-retire-records-to-free-metadata-or-raise = 記録を削除してメタデータ領域を空けるか、上限を増やしてください。Liquid がファイルを自動削除することはありません。

resources-tui-observed-logical-use = 観測した論理使用量

resources-tui-current-observation = 現在の観測値

resources-tui-last-observation-refresh = 最後の観測値 · 更新してください

resources-tui-no-observation-connect-to-the-daemon = 未計測 · デーモンに接続してください

resources-tui-invalid-counters-refresh-the-connection = カウンターが無効です。再接続してください

resources-tui-accounting-revision = 使用量のリビジョン

resources-tui-other-metadata = その他のメタデータ

resources-tui-retained-jobs = 保持しているジョブ

resources-tui-anchors = アンカー

resources-tui-accepted-requests = 受付済みリクエスト

resources-tui-retired-jobs = 削除済みジョブ

resources-tui-ledger-blocks = 台帳のブロック数

resources-tui-ledger-generations = 台帳の世代数

resources-tui-event-count = イベント数

resources-tui-text-utf-8-integer-8-logical-b = TEXT は UTF-8、INTEGER は論理上 8 B。

resources-tui-observed-logical-counts-quotas-and-reservations-are = 観測した論理件数です。上限と予約容量はプールごとに適用されます。

resources-tui-not-disk-size-db-wal-indexes-backups = ディスク使用量、DB/WAL、インデックス、バックアップ、RSS は含みません。

resources-tui-downloaded-file-payload-bytes-are-outside-these = ダウンロードしたファイルの本体は集計に含みません。

resources-tui-revision-refreshed-four-fields-kept = リビジョンを更新しました。4 項目の入力は保持されています。

resources-tui-wait-for-resource-confirmation-fields-are-kept = リソース設定の確定を待ってください。入力は保持されています。

resources-tui-refresh-the-daemon-observation-before-applying = 適用前にデーモンの観測値を更新してください。

resources-tui-quotas-changed-compare-and-refresh-the-revision = 上限が変更されました。比較してリビジョンを更新してください。下書きは保持されています。

resources-tui-use-whole-bytes-from-65536-to-1099511627776 = プールごとに 65536～1099511627776 バイトの整数を指定してください。

resources-tui-refresh-revision = [ リビジョンを更新 ]

resources-tui-discard-edit = [ 編集を破棄 ]

resources-tui-compare-baseline-current-edited = [ 基準値/現在値/編集値を比較 ]

resources-tui-lowering-preserves-credit-no-file-deletion = 上限を下げても予約済み容量を保持し、ファイルは削除しません。

resources-tui-events-b = イベント（B）

resources-tui-field-mode = モード

resources-tui-field-stream-ceiling = ストリーム数の上限

resources-tui-field-bytes-per-second = バイト/秒（0: 無制限）

resources-tui-field-link-1 = リンク 1

resources-tui-field-link-2 = リンク 2

resources-tui-field-link-3 = リンク 3

resources-tui-field-link-4 = リンク 4

resources-tui-field-active-jobs = 実行中のジョブ

resources-tui-field-global-streams = 全体のストリーム数

resources-tui-field-host-streams = ホスト別ストリーム数

resources-tui-field-volume-writers = ボリューム別ライター数

resources-tui-field-global-rate = 全体のバイト/秒（0: 無制限）

resources-tui-field-host-rate = ホスト別のバイト/秒（0: 無制限）

resources-tui-field-value = { $label }: { $value }

resources-tui-current-value = 現在値: { $value }

resources-tui-edited-value = 編集値: { $value }

resources-tui-labelled-value = { $label }: { $value }

resources-tui-na = 該当なし

resources-tui-bytes = { $value } B

resources-tui-count-limit = { $label }: { $count } / { $limit }

resources-tui-metadata-http-url = HTTP URL

resources-tui-metadata-strong-etag = 強い ETag

resources-tui-metadata-execution-base = 実行基準の JSON

resources-tui-metadata-legacy-record = 旧形式の非公開記録

resources-tui-metadata-transition-growth = 状態遷移に伴う増加分

resources-tui-metadata-private-page = 非公開ページ

resources-tui-metadata-public-job = 公開用ジョブ DTO

resources-tui-metadata-diagnostic-text = 診断テキスト

resources-tui-metadata-diagnostic-code = 診断コード

resources-tui-metadata-metric-reason = 測定理由

resources-tui-pool-job-json = ジョブ JSON

resources-tui-pool-metadata = メタデータ

resources-tui-pool-ledger = 台帳

resources-tui-pool-events = イベント

resources-tui-pool-commitment = { $label }: { $used } + { $reserved } = { $committed } / { $quota } B { $over }

resources-tui-active-reservations-count = 有効な予約: { $active } · 受付待ち: { $pending }

resources-tui-legacy-reservations-count = 旧形式の遷移: { $transitions }、旧形式の操作予定に対する予約: { $intents }

resources-tui-quota-caption = 割当量、下書き r{ $revision } / { $observed }
    F2 使用量 | F3 上限

resources-tui-quota-baseline-current = 編集開始時: { $base } | 現在: { $current }

resources-tui-quota-job-json = ジョブ JSON (B)

resources-tui-quota-metadata = メタデータ (B)

resources-tui-quota-ledger = 台帳 (B)

resources-tui-quotas-saved = ストレージ割当量を保存しました。

resources-tui-unexpected-quota-ack = 割当量の応答が予期した内容と異なります。リビジョンを更新し、内容を確認してから再適用してください。下書きは保持されています。

resources-gui-accepted-requests-2 = 受理済みリクエスト

resources-gui-active-jobs-1-64 = 実行中のジョブ数 (1～64)

resources-gui-apply-quotas = 割当量を適用

resources-gui-back-keep-draft = 下書きを保持して戻る

resources-gui-back-keep-drafts = 下書きをすべて保持して戻る

resources-gui-ctrl-enter-applies-quotas-tab-moves-through-four-fields = Ctrl+Enter で割当量を適用。Tab で 4 つの入力欄、比較、操作を移動。Esc で両方の下書きを保持します。

resources-gui-ctrl-enter-saves-resources-tab-moves-through-the-six = Ctrl+Enter でリソース設定を保存。Tab で 6 つの入力欄と操作を移動。Esc で下書きを保持します。

resources-gui-diagnostic-code = 診断コード

resources-gui-diagnostic-text = 診断メッセージ

resources-gui-discard-edit = 編集を破棄

resources-gui-discard-edit-load-current-values = 編集を破棄して現在値を読み込む

resources-gui-download-limits = ダウンロード上限

resources-gui-edit-discarded-all-six-fields-now-show-the-current = 編集を破棄しました。6 つの欄に現在の上限を表示しています。変更は適用されていません。

resources-gui-events-b = イベント (B)

resources-gui-execution-base-json = 実行基準の JSON

resources-gui-four-logical-byte-quotas-from-65536-b-to-1 = 4 つの論理バイト割当量をそれぞれ 65536 B～1 TiB で指定します。引き下げても予約済み容量と実行中のダウンロードは維持されます。新規受付や容量の追加は待機または拒否される場合があります。記録を退役させると、ファイルを削除せずにメタデータ容量を解放します。新規受付時に JSON を最大 540672 B、メタデータを最大 65536 B 予約するため、小さな割当量では受け付けられない場合があります。イベントはバイト数と直近 1024 件の範囲に従って整理され、永続予約は行いません。これらはディスクの実空き容量や RSS の値ではありません。

resources-gui-global-speed-bytes-s-empty-or-0-for-no = 全体の速度 (バイト/秒、空欄または 0 で制限なし)

resources-gui-global-streams-1-64 = 全体のストリーム数 (1～64)

resources-gui-http-url = HTTP URL

resources-gui-individual-metadata-limits = 個別のメタデータ上限

resources-gui-job-anchors-2 = ジョブのアンカー

resources-gui-job-and-anchor-json = ジョブとアンカーの JSON

resources-gui-ledger-blocks = 台帳ブロック

resources-gui-ledger-generations = 台帳の世代

resources-gui-legacy-private-record = 旧形式の非公開記録

resources-gui-limits-changed-in-another-client-compare-current-values-and = 別のクライアントが上限を変更しました。現在値と比較し、リビジョンを更新してください。下書きは保持されています。

resources-gui-limits-saved-for-all-downloads-in-this-profile = このプロファイルのすべてのダウンロードに対する上限を保存しました。

resources-gui-live-limits-for-all-downloads-in-this-profile-when = このプロファイル全体に適用される現在の上限です。同時実行数を減らしても進行中のダウンロードは続行し、後続のジョブが待機します。速度はファイルのバイト数から算出し、TLS/TCP の通信量は含みません。

resources-gui-logical-profile-bytes-text-counts-its-original-utf-8 = プロファイルの論理バイト数は、TEXT を元の UTF-8 バイト数、NULL 以外の INTEGER を各 8 バイトとして数えます。JSON には退役済みアンカー、台帳には保持中の旧世代も含みます。合計には SQLite の物理容量、索引、WAL、バックアップ、ダウンロードしたファイル、メモリや RSS を含みません。論理割当量と予約はプールごとに適用されます。「ストレージ割当量」を参照してください。

resources-gui-logical-profile-storage-usage = プロファイルの論理ストレージ使用量

resources-gui-logical-total = 論理合計

resources-gui-metric-reason = 測定値の理由

resources-gui-n-a = 該当なし

resources-gui-no-daemon-observation-yet-connect-the-profile-to-read = デーモンからまだ観測値を取得していません。プロファイルに接続してストレージ使用量を読み取ってください。

resources-gui-no-own-cap = 個別上限なし

resources-gui-no-valid-storage-observation-yet-the-daemon-will-be = 有効なストレージ観測値がまだありません。デーモンに再度問い合わせます。

resources-gui-other-metadata = その他のメタデータ

resources-gui-private-page = 非公開ページ

resources-gui-public-job-dto = 公開ジョブ DTO

resources-gui-quotas-changed-in-another-client-compare-current-values-and = 別のクライアントが割当量を変更しました。現在値と比較し、リビジョンを更新してください。入力内容は保持されています。

resources-gui-read-only-individual-technical-limits-for-this-version-these = このバージョンで個別に適用される技術上の上限です。読み取り専用です。4 つのストレージプールの全体割当量と予約は「ストレージ割当量」で確認・編集できます。

resources-gui-reconnected-inspect-current-quotas-and-refresh-revision-before-retrying = 再接続しました。現在の割当量を確認してリビジョンを更新してから再試行してください。入力内容は保持されています。

resources-gui-reconnected-review-current-values-and-refresh-the-revision-before = 再接続しました。現在値を確認してリビジョンを更新してから再度保存してください。入力内容は保持されています。

resources-gui-refresh-revision-keep-fields = 入力内容を保持してリビジョンを更新

resources-gui-resources = リソース

resources-gui-resume-ledger = 再開台帳

resources-gui-retained-events = 保持中のイベント

resources-gui-retained-records-2 = 保持中の記録

resources-gui-retired-records = 退役済みの記録

resources-gui-revision-refreshed-edited-fields-are-kept-no-changes-were = リビジョンを更新しました。編集内容は保持され、変更はまだ適用されていません。確認してから保存してください。

resources-gui-revision-refreshed-four-fields-are-kept = リビジョンを更新しました。4 つの欄の入力内容は保持されています。

resources-gui-shared-resources = 共有リソース

resources-gui-speed-per-host-bytes-s-empty-or-0-for = ホスト別速度 (バイト/秒、空欄または 0 で制限なし)

resources-gui-storage-observation-is-inconsistent-values-are-unavailable-reconnect-the = ストレージ観測値に矛盾があるため表示できません。プロファイルに再接続して再取得してください。

resources-gui-storage-quotas = ストレージ割当量

resources-gui-storage-quotas-saved-for-this-profile = このプロファイルのストレージ割当量を保存しました。

resources-gui-storage-usage = ストレージ使用量

resources-gui-storage-usage-is-read-only-tab-moves-through-panes = ストレージ使用量は読み取り専用です。Tab で各ペインと「戻る」を移動し、Esc で上限の下書きを保持します。

resources-gui-streams-per-host-1-64 = ホスト別ストリーム数 (1～64)

resources-gui-the-revision-changed-fields-are-kept-refreshing-the-revision = リビジョンが変更されました。入力内容は保持されています。リビジョンを更新しても下書きは適用されません。

resources-gui-transition-growth = 状態遷移による増加量

resources-gui-use-whole-bytes-from-65536-to-1099511627776-per-pool = プールごとに 65536～1099511627776 の整数バイトを指定してください。

resources-gui-used-reserved-committed-quota-logical-bytes = 使用量 + 予約 = 確保済み / 割当量 (論理バイト)

resources-gui-view-download-limits-keep-fields = 入力内容を保持してダウンロード上限を表示

resources-gui-view-logical-storage-usage-keep-fields = 入力内容を保持して論理ストレージ使用量を表示

resources-gui-view-storage-quotas-keep-both-drafts = 両方の下書きを保持してストレージ割当量を表示

resources-gui-waiting-for-resource-confirmation-you-can-view-the-panes = リソース設定の確認を待っています。各ペインを表示できます。両方の下書きは保持されています。

resources-gui-writers-per-volume-1-64 = ボリューム別書き込み数 (1～64)

resources-gui-byte-value = { $value } B

resources-gui-commitment = { $used } + { $reserved } = { $committed } / { $quota } B

resources-gui-commitment-over = { $used } + { $reserved } = { $committed } / { $quota } B · 割当量超過

resources-gui-count-capacity = 現在の件数上限: 保持中の記録 { $records } 件、ジョブのアンカー { $anchors } 件、受理済みリクエスト { $requests } 件。アンカーには退役済み記録を含みます。デスクトップと端末はプロファイルごとにこの上限を共有します。

resources-gui-count-value = { $value } / { $maximum }

resources-gui-current-limits = 現在の r{ $revision }: { $summary }

resources-gui-draft-revision-value = 下書きのリビジョン r{ $revision }

resources-gui-invalid-limits-help = ジョブ数、ストリーム数、ボリューム別書き込み数は 1～64 の整数で指定してください。速度は最大 1 TiB/秒まで、バイト/秒の整数で指定できます。空欄または 0 で速度制限を解除します。

resources-gui-job-json = ジョブ JSON

resources-gui-job-json-bytes = ジョブ JSON (B)

resources-gui-labelled-value = { $label }: { $value }

resources-gui-last-limits = 最後に確認した上限 r{ $revision }: { $summary }

resources-gui-ledger-bytes = 台帳 (B)

resources-gui-limits-reply-mismatch = 応答が送信したリビジョンまたは 6 つの値と一致しません。適用を確認できていません。下書きを保持し、現在値を確認してください。

resources-gui-limits-summary = 実行中: { $active } · 全体ストリーム数: { $global } · ホスト別ストリーム数: { $host } · ボリューム別書き込み数: { $writers } · 全体速度 (バイト/秒): { $global-rate } · ホスト別速度 (バイト/秒): { $host-rate }

resources-gui-metadata-bytes = メタデータ (B)

resources-gui-observation-failed = デーモンの状態を更新できませんでした: { $error }。直近の観測値を保持したまま再取得します。上限の下書きは維持されます。

resources-gui-quota-comparison = 編集開始時: { $baseline } · 現在: { $current }

resources-gui-quota-reply-mismatch = 応答が送信したリビジョンまたは 4 つの割当量と一致しません。適用を確認できていません。下書きを保持し、現在の割当量を確認してください。

resources-gui-quota-revisions = 割当量の下書き r{ $draft } · 観測値 { $current }

resources-gui-reservation-counts = 有効な予約: { $active } · 受理待ち: { $pending } · 旧形式の遷移: { $transitions } · 旧形式の操作予定に対する予約: { $intents }

resources-gui-revision-value = r{ $revision }

resources-gui-save-resources = リソース設定を保存

resources-gui-storage-status-current = ストレージ観測値 r{ $revision } · デーモンの状態で更新済み。

resources-gui-storage-status-offline = ストレージ観測値 r{ $revision } · オフラインです。直近の観測値は古い可能性があります。

resources-gui-storage-status-stale = ストレージ観測値 r{ $revision } · 現在の状態を取得できません。直近の観測値は古い可能性があります。

resources-gui-strong-etag = 強い ETag

resources-gui-waiting-for-confirmation = 確認待ち…

resources-home-observation-current = デーモンの現在の観測値です。以下の概要は同じ観測時点のものです。

resources-home-observation-last-known = 最後に確認した有効な観測値です。更新されていないため古い可能性があります。下書きは保持されています。

resources-home-observation-unavailable = 有効なデーモン観測値がまだありません。プロファイルに接続し、設定の概要を読み取ってください。

resources-home-observation-value-unavailable = 有効な観測値なし

pc-gui-group = このプロファイルの全ダウンロードを操作

pc-gui-schedule-review = スケジュールの確認が必要です。新規開始は停止中です。スケジュールを確認するか無効にしてください。実行中のジョブは現在の状態を維持します。

pc-gui-review-schedule = スケジュールを確認

pc-gui-pause-label = このプロファイルを一時停止して書き込み完了を待つ

pc-gui-continue-label = このプロファイルが一時停止したジョブのみ続行

pc-gui-refresh = 状態を更新

pc-gui-scope = 対象範囲

pc-gui-scope-detail = 一時停止は新たな実行を止め、実行中のジョブの書き込みバリアを待ちます。続行時も、キューに保存したジョブと個別に一時停止したジョブはそのままです。安全に再開できないダウンロードを再始動することはありません。

pc-gui-unknown-guidance = 更新して同じリクエストの状態を確認してください。追跡を破棄してもデーモンの操作は続きます。

pc-gui-discard = 追跡を破棄

pc-gui-unobserved = プロファイル: 観測待ち

pc-gui-profile-state = プロファイル: { $phase }

pc-gui-last-known = { $status } · 最後に確認した状態

pc-gui-receipt = { $action }: { $phase } · リクエスト { $request } · 想定リビジョン { $revision }

pc-gui-cohort = リビジョン { $revision } · 対象 { $included } · 保留 { $pending } · 一時停止 { $paused } · スキップ { $skipped } · 続行 { $continued }

appearance-title = 表示設定
appearance-compact = コンパクト表示
appearance-confirm-exit = 転送中に閉じるときに確認する
appearance-on = オン
appearance-off = オフ
appearance-saving = 保存中…
appearance-failed = 保存できませんでした。サービスとの接続を確認して、もう一度お試しください。
appearance-close-remember = 記憶して閉じる
appearance-close-title = Liquid を閉じますか？
appearance-close-info = バックグラウンドで転送が続きます。このプロファイルをもう一度開くと確認できます。
appearance-close-now = クライアントを閉じる
appearance-stay = 戻る
appearance-hint = このプロファイルでは、デスクトップとターミナルで設定を共有します。

activity-title = 転送中
activity-open = 項目を選ぶと、ジョブを確認できます。
activity-tools = F10 でツールを開く
activity-count = { $group } · { $count }
activity-recent = 最近の転送
activity-history-error = 転送履歴を一部読み込めませんでした。
activity-all = すべて表示
activity-technical = 技術情報
activity-selected-files = 選択したファイル
