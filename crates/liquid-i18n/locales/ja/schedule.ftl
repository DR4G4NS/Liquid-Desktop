## Schedule. Missing translations use the English catalog.

schedule-enabled = 有効

schedule-disabled = 無効

schedule-not-set = 未設定

schedule-yes = はい

schedule-no = いいえ

schedule-day-mon = 月曜日

schedule-day-tue = 火曜日

schedule-day-wed = 水曜日

schedule-day-thu = 木曜日

schedule-day-fri = 金曜日

schedule-day-sat = 土曜日

schedule-day-sun = 日曜日

schedule-result-idle = 保留中の操作なし

schedule-result-saved = 無効のまま保存済み

schedule-result-disabled = 無効

schedule-result-removed = 削除済み

schedule-result-paused = 自動一時停止が完了

schedule-result-continued = 自動続行が完了

schedule-result-skipped-manual = 手動の一時停止を維持

schedule-result-waiting-barrier = 未完了の書き込み待ち

schedule-result-deferred-quota = 割当量不足により続行待ち

schedule-result-manual-override = 次の切り替え時刻まで手動制御

schedule-result-clock-behind = 時計が最後に確定した切り替え時刻より前です

schedule-result-needs-review = 新しいダウンロードを受け付ける前に確認が必要です

schedule-month-jan = 1月

schedule-month-feb = 2月

schedule-month-mar = 3月

schedule-month-apr = 4月

schedule-month-may = 5月

schedule-month-jun = 6月

schedule-month-jul = 7月

schedule-month-aug = 8月

schedule-month-sep = 9月

schedule-month-oct = 10月

schedule-month-nov = 11月

schedule-month-dec = 12月

schedule-date = { $year }年{ $month }{ $day }日 { $clock }

schedule-date-utc = { $date } UTC

schedule-date-transition = { $local } ({ $offset }、UTC { $utc })

schedule-date-unavailable = 日付を取得できません

schedule-problem-conflict = 別のクライアントがスケジュールを変更しました。状態を更新し、現在のリビジョンを明示的に採用してから再送してください。コード: { $code }。

schedule-problem-stale = このプレビューは古くなりました。更新し、影響を確認してから有効化してください。コード: { $code }。

schedule-problem-indeterminate = 結果を確認できませんでした。リクエストの識別子を保持して状態を読み取り、確認せずに操作を繰り返さないでください。コード: { $code }。

schedule-problem-owner-limit = 一時停止の対象ジョブ数が制御可能な件数を超えています。実行中のジョブを減らして再度確認してください。コード: { $code }。

schedule-problem-not-configured = スケジュールが保存されていません。まず時間帯を無効のまま保存し、プレビューを確認してから有効化してください。コード: { $code }。

schedule-problem-quota = この操作に必要なメタデータの割当容量が不足しています。「リソース」を確認するか不要な記録を退役させてから、状態を更新してください。コード: { $code }。

schedule-problem-origin = この識別子は自動制御用です。新しい手動操作には新しい識別子を使ってください。コード: { $code }。

schedule-problem-input = スケジュールの入力が無効です。下書きを保持し、曜日、開始と終了が異なる時刻かどうか、IANA タイムゾーンを確認してください。コード: { $code }。

schedule-problem-calendar = 対応する暦の範囲内で時間帯を計算できませんでした。日付とタイムゾーンを確認し、新しいプレビューを要求してください。コード: { $code }。

schedule-problem-invalid-view = 受信した状態が無効です。最後の有効な表示は保持されています。操作前に更新してください。コード: { $code }。

schedule-problem-zone = デーモンが固定しているデータにこの IANA タイムゾーンがありません。正確な名前を確認してもう一度プレビューしてください。コード: { $code }。

schedule-problem-technical = 個別の翻訳がない技術エラー ({ $code })。操作の診断を確認し、状態を更新してから再試行してください。

schedule-gui-activation-requirements = まずこの指定を無効のまま保存してください。有効化には、同じ指定、最新のプレビュー、観測済みのスケジュールとプロファイルのリビジョンが必要です。

schedule-gui-back = スケジュールに戻る

schedule-gui-disable = スケジュールを無効化

schedule-gui-disabled-description = スケジュールを保存し、無効にしました。

schedule-gui-discard-tracking = ローカルの追跡を破棄

schedule-gui-draft-only = 保存済みスケジュールはありません。入力内容はローカルの下書きです。

schedule-gui-edge-close = 時間帯の終了

schedule-gui-edge-open = 時間帯の開始

schedule-gui-editor-policy = プロファイルに週ごとの時間帯を 1 つ設定します。存在しない現地時刻では時間帯全体をスキップし、重複する時刻では早い方を使います。サスペンド後は直近の遷移のみ反映します。

schedule-gui-enable = スケジュールを有効化

schedule-gui-enabled-description = デーモンでスケジュールを有効化しました。

schedule-gui-end-label = 終了 · HH:MM

schedule-gui-field-days-error = 開始曜日を少なくとも 1 つ選んでください。

schedule-gui-field-end-error = 終了は開始と異なる HH:MM で入力してください。開始より早い時刻は翌日の終了になります。

schedule-gui-field-start-error = 開始は 00:00～23:59 の HH:MM で入力してください。

schedule-gui-field-zone-error = タイムゾーンには America/Mexico_City など 64 バイト以内の ASCII の IANA 名を入力してください。

schedule-gui-last-known = 最後に確認した状態です。操作前にデーモンの状態を更新してください。

schedule-gui-notice-confirmed = 操作の受領記録を確認しました。スケジュールの結果を確認してください。一時停止は書き込み完了待ちの場合があります。

schedule-gui-notice-discarded = ローカルの追跡を破棄しました。デーモンの操作はキャンセルも再送もしていません。

schedule-gui-notice-refreshed = 状態とリビジョンを更新しました。下書きは保持されています。

schedule-gui-operation-scope = 保存すると無効になります。無効化や削除を行ってもプロファイルは再開しません。保留と個別の一時停止は保持されます。クライアントを閉じてもデーモンは動き続けますが、コンピューターを復帰させたり、デーモン停止中に処理したりはしません。

schedule-gui-overnight = 選択した開始曜日の翌日に終了します。

schedule-gui-owns-pause = このスケジュールが一時停止を取得しました。復旧可能な対象ジョブだけを続行できます。

schedule-gui-preview-action = プレビュー · 変更なし

schedule-gui-preview-closed-effect = 今有効化すると新規開始を止め、プロファイルが開いていれば転送の一時停止を要求します。手動の一時停止は保持し、書き込みと公開の完了を待ちます。

schedule-gui-preview-expired = プレビューが期限切れか、状態が変わりました。更新してから有効化してください。

schedule-gui-preview-open-effect = 今有効化すると、このスケジュールが取得した一時停止だけを続行できます。手動の一時停止は再開しません。

schedule-gui-preview-pending = デーモンが予定を返すとプレビューを表示します。読み取るだけではスケジュールは有効になりません。

schedule-gui-preview-title = スケジュールのプレビュー

schedule-gui-refresh-preview = プレビューを更新

schedule-gui-refresh-state = 状態とリビジョンを更新 · F5

schedule-gui-remove = スケジュールを削除

schedule-gui-save = 無効のまま保存

schedule-gui-stale-revision = 別のクライアントがスケジュールを変更しました。リビジョンを更新してください。編集内容は保持されています。

schedule-gui-start-days = 開始曜日

schedule-gui-start-label = 開始 · HH:MM

schedule-gui-title = プロファイルの週間スケジュール

schedule-gui-unknown-help = 同じリクエストの受領記録を読み取ります。追跡を破棄してもデーモンの操作はキャンセルも再実行もされません。

schedule-gui-unobserved = スケジュールはまだ取得されていません。

schedule-gui-waiting-response = 応答を待っています。下書きは保持されています。

schedule-gui-zone-label = IANA タイムゾーン · 明示指定

schedule-gui-field-aria = { $label }、例: { $example }

schedule-gui-pending-failure = { $phase } · { $details }

schedule-gui-technical-failure = 技術情報 (一部省略の場合あり): { $details }

schedule-gui-manual-until = { $until } まで手動制御

schedule-gui-last-transition = 最後に記録した遷移: { $time }

schedule-gui-preview-meta = IANA { $version } · UTC とオフセットを明示 · 計算時刻 { $computed }

schedule-gui-preview-edge = { $kind } · { $time }

schedule-gui-day-selected = { $day }: 選択中

schedule-gui-day-unselected = { $day }: 未選択

schedule-gui-omitted = 対象期間内に存在しない現地時刻のため省略した時間帯: { $count } 件。

schedule-gui-phase-awaiting-ack = 応答待ち

schedule-gui-phase-awaiting-barrier = 永続化バリア待ち

schedule-gui-phase-settled = 確認済みの状態

schedule-gui-phase-rejected = リクエストを拒否

schedule-gui-phase-indeterminate = 結果が未確認です。現在の状態を確認してください

schedule-gui-phase-reconciled = 状態を取得しました。元の受付を証明するものではありません

schedule-gui-error-preview-changed = スケジュールまたはプロファイルが変わりました。状態とプレビューを更新してください。下書きは保持されています。

schedule-gui-error-read-timed-out = 読み取りを打ち切りました。明示的に更新してください。下書きは保持されています。

schedule-tui-refreshed-conflict = 編集内容は保持されています。リビジョンを比較し、新しい操作予定を登録する前に「現在のリビジョンを使用」を選び、再度プレビューしてください。

schedule-tui-refreshed = 状態を更新しました。ローカルの編集は保持されています。

schedule-tui-read-expired = 読み取り期限が切れました。F5 で再取得できます。下書きと保留中の操作予定は保持されています。

schedule-tui-preview-unconfirmed = プレビューを確認できませんでした。編集内容を保持して再度要求してください。

schedule-tui-preview-mismatch = 編集内容が変わったか、応答が要求と一致しません。もう一度プレビューしてください。

schedule-tui-conflict-guidance = F5 で編集内容を保持します。リビジョンを比較し、「現在のリビジョンを使用」を選んでから再保存してください。

schedule-tui-receipt-confirmed = 受領記録を確認しました。保存、無効化、削除でプロファイルが再開することはありません。

schedule-tui-preview-blocked = 次のプレビューに進む前に状態を更新し、保留中の操作結果を照合してください。

schedule-tui-complete-editor = まず無効な時間帯を保存するか、編集を完了してください。

schedule-tui-profile-observation-required = プロファイル制御の有効な観測値が必要です。

schedule-tui-requesting-preview = デーモンにプレビューを要求しています。保存や有効化は行いません。

schedule-tui-mutation-blocked = 保留中の受領記録を更新または確認してください。操作予定は再送しません。

schedule-tui-enable-stale = 保存した時間帯を有効にするには、最新のプレビューと変更されていないプロファイルのリビジョンが必要です。再度プレビューしてください。

schedule-tui-paste-invalid = この欄の上限内で 1 行だけ貼り付けてください。

schedule-tui-discard-prefix = ローカルの操作予定を破棄しました:

schedule-tui-discard-effect = デーモンの操作は再送もキャンセルもしていません。

schedule-tui-rebased = 基本状態を更新しました。入力内容は保持されています。保存前に確認してください。

schedule-tui-field-limit = 入力欄の上限に達しました。入力の切り詰めは行っていません。

schedule-tui-action-edit = 週間の時間帯を編集

schedule-tui-action-preview-saved = 保存した時間帯をプレビュー

schedule-tui-action-disable = 無効化 (再開しない)

schedule-tui-action-review-enable = 有効化の内容を確認

schedule-tui-action-remove = 設定を削除

schedule-tui-action-refresh = 状態/受領記録を更新

schedule-tui-action-back = 戻る

schedule-tui-action-create = ローカルの下書きを作成/再開

schedule-tui-action-enable = 現在の時間帯を有効化

schedule-tui-action-preview-back = 編集を保持して戻る

schedule-tui-action-preview-refresh = プレビューを更新

schedule-tui-action-remove-confirm = 削除 (プロファイルは現状を維持)

schedule-tui-action-remove-keep = 設定を保持

schedule-tui-action-discard-tracking = ローカルの操作予定を破棄

schedule-tui-request-preview = プレビューを要求してください。

schedule-tui-remove-explanation = このスケジュールを削除しても受付を開いたり、ジョブやファイルを変更したりはしません。

schedule-tui-unavailable = スケジュールを使用できません。F5 で状態を読み取れます。

schedule-tui-stale = 最後に取得した状態です。変更前に更新してください。

schedule-tui-reading = 状態/受領記録を読み取り中…

schedule-tui-preview-computing = デーモンがプレビューを計算中…

schedule-tui-cannot-enable = 有効にできません。この時間帯を保存するか、プレビューと CAS を更新してください。

schedule-tui-help-days = ←/→ 曜日  Space 切り替え  Tab 入力欄
    Esc 保持  F5 状態

schedule-tui-help-edit = Tab 入力欄/操作  Enter 選択
    Esc 保持  F5 状態  Ctrl+U クリア

schedule-tui-help-actions = Tab 操作  Enter 選択  Esc 戻る
    F5 状態  PageUp/PageDown 情報

schedule-tui-editing = 編集中

schedule-tui-current = 現在

schedule-tui-policies = 保存すると無効化し、再開しません。欠けた時刻はスキップ、重複は早い方、実行漏れは直近のみ反映。

schedule-cli-overnight = 翌日に終了

schedule-cli-empty = このプロファイルに週間の時間帯を 1 つ作成します。

schedule-cli-admission-blocked = スケジュールにより受付を停止しています。確認または無効化してください。手動のプロファイル制御は開いている場合があります。

schedule-cli-preview-readonly = プレビューのみ。保存や有効化は行いません。

schedule-cli-preview-current-open = 現在: このスケジュール自身が一時停止した場合に限り続行できます。

schedule-cli-preview-current-close = 現在: バリア付きでプロファイルの一時停止を要求します。

schedule-cli-preview-policies = 欠けた時刻: 時間帯をスキップ | 重複: 早い方 | 実行漏れ: 直近の遷移を反映

schedule-cli-unknown-guidance = 再試行前に schedule get を確認してください。元の nonce、リビジョン、パラメーターをそのまま保持してください。

schedule-tui-day-mon = 月

schedule-tui-day-tue = 火

schedule-tui-day-wed = 水

schedule-tui-day-thu = 木

schedule-tui-day-fri = 金

schedule-tui-day-sat = 土

schedule-tui-day-sun = 日

schedule-tui-days-required = 曜日を少なくとも 1 つ選んでください

schedule-tui-distinct-times = 開始と終了に異なる時刻を指定してください

schedule-tui-read-first = F5 でスケジュールを読み取ってください

schedule-tui-technical-error = 技術情報 (一部省略の場合あり): { $detail }

schedule-tui-discarded = ローカルの操作予定を破棄しました: { $request }。デーモンの操作は再送もキャンセルもしていません。

schedule-tui-edit-revisions = 編集中 r{ $revision } | 現在 r{ $current }

schedule-tui-pending-receipt = { $phase } | { $request }

schedule-tui-action-position = { $marker } { $position }/{ $total } { $action }

schedule-tui-field-days = 曜日

schedule-tui-field-start = 開始

schedule-tui-field-end = 終了

schedule-tui-field-zone = IANA タイムゾーン

schedule-tui-field-preview = プレビュー

schedule-tui-field-save = 無効のまま保存

schedule-tui-field-use-revision = 現在のリビジョンを使用

schedule-tui-field-discard-edit = 編集を破棄して保存済みの値を読み込む

schedule-tui-field-back = 編集を保持して戻る

schedule-tui-phase-awaiting-ack = 受領記録待ち

schedule-tui-phase-awaiting-barrier = バリア待ち

schedule-tui-phase-indeterminate = 結果未確認

schedule-tui-phase-settled = 確認済み

schedule-tui-phase-rejected = 拒否

schedule-tui-phase-reconciled = 状態を確認済み

schedule-cli-state-header = スケジュール r{ $revision } | { $enabled }

schedule-cli-spec = { $days } { $start }-{ $end } | { $zone }

schedule-cli-state-result = 前回の結果: { $result }

schedule-cli-state-override = 手動設定の期限: { $time }

schedule-cli-state-transition = 最後の遷移: { $time }

schedule-cli-tzdb = tzdb { $version } / { $hash }

schedule-cli-state-receipt = 受領記録: { $request } / { $digest }

schedule-cli-preview-computed = 計算時刻: { $time } | tzdb { $version }

schedule-cli-preview-open = 許可 | { $time }

schedule-cli-preview-close = 一時停止 | { $time }

schedule-cli-preview-omitted = 省略した時間帯: { $count }

schedule-cli-preview-stamp = スタンプ: { $stamp }

schedule-cli-error-days = ISO 曜日名 mon,tue,wed,thu,fri,sat,sun をコンマ区切りで指定してください

schedule-cli-error-repeat-day = 曜日が重複しています

schedule-cli-error-empty-days = 曜日を少なくとも 1 つ選んでください

schedule-cli-error-stamp = スタンプには小文字の 64 桁の 16 進数を指定してください

schedule-cli-transport-error = スケジュールのデーモンを確認できませんでした。技術情報: { $detail }

schedule-cli-unknown-detail = 結果未確認: { $detail }

schedule-cli-unknown-intent = この操作予定を保持してください: { $request } / r{ $revision } / { $digest }

schedule-cli-unknown-replay = --profile-revision { $revision } --preview-stamp { $stamp }

schedule-cli-help-about = プロファイルの週間スケジュール。プレビューと有効化は明示的に行います。

schedule-cli-help-policies = 保存すると無効になります。無効化や削除ではプロファイルは続行しません。Gap=SkipWindow、Fold=Earlier、Misfire=ReconcileLatest。

schedule-cli-help-get = 設定、手動の上書き、最後の結果を読み取ります。操作は実行しません。

schedule-cli-help-preview = 遷移を最大 4 件プレビューします。保存や有効化は行いません。

schedule-cli-help-save = 常に無効のまま保存し、プロファイルの一時停止は保持します。

schedule-cli-help-enable = デーモンのプレビューとプロファイルの CAS を使って有効化します。保留中のジョブの開始や失敗したジョブの再試行は行いません。

schedule-cli-help-disable = 今後の自動操作を無効にします。プロファイルの一時停止を再開することはありません。

schedule-cli-help-remove = 設定を削除します。ジョブ、ファイル、現在の一時停止は保持します。

schedule-cli-help-days = 開始曜日: mon,tue,wed,thu,fri,sat,sun。月曜がビット 0 です。

schedule-cli-help-start = 現地の開始時刻を 24 時間制の HH:MM で指定します。

schedule-cli-help-end = 開始と異なる終了時刻を HH:MM で指定します。開始より早い時刻は翌日となります。

schedule-cli-help-zone = America/Mexico_City などの正確な IANA タイムゾーン。デーモンが規則を検証します。

schedule-cli-help-request = 操作予定の UUID。照合時は元のリビジョンとパラメーターを保持してください。

schedule-cli-help-revision = 観測済みのスケジュールのリビジョン。省略時は 1 回だけ読み取ります。

schedule-cli-help-profile-revision = 元のプレビュースタンプに紐付くプロファイル制御のリビジョン。

schedule-cli-help-preview-stamp = プレビューの正確なスタンプ。これらのオプションを省略すると、状態を読み取って新しいプレビューを要求します。

schedule-cli-help-limit = 遷移の数 (1～4)。

schedule-cli-help-json = バージョン付き JSON 出力。進捗は標準出力に書き込みません。

schedule-cli-help-no-color = 色を無効にします。NO_COLOR の指定も尊重します。

schedule-cli-help-lang = 表示メッセージの言語。

schedule-cli-help-profile = 共有ローカルデーモンのプロファイル。

pc-phase-running = 受付中

pc-phase-pausing = 一時停止中: バリア待ち

pc-phase-paused = プロファイルは一時停止中

pc-action-pause = プロファイルを一時停止

pc-action-continue = プロファイルを続行

pc-conflict = プロファイルが変わりました。別のリクエストを送る前に状態を更新してください。コード: { $code }。

pc-barriers = 未完了の書き込みが終わるのを待ち、プロファイルを更新してください。コード: { $code }。

pc-indeterminate = 別の操作を行う前に、同じリクエストの受領記録を読み取ってください。コード: { $code }。

pc-invalid = プロファイルの状態が無効です。直近の観測値を更新してください。コード: { $code }。
