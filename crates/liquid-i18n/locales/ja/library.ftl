## Library. Missing translations use the English catalog.

library-common-cursor-stale = ライブラリが変わりました。検索条件を保持して先頭ページに戻ってください。({ $code })

library-common-invalid-query = 検索条件を確認してください。検索語は最大 256 バイト、1 ページの記録数は 1～32 件です。({ $code })

library-common-conflict = 記録が変わりました。次の操作を確定する前に、現在のリビジョンを確認してください。({ $code })

library-common-retired = 記録は退役済みです。受理の記録とファイルは保持されています。({ $code })

library-common-not-found = 記録が見つかりません。ライブラリを更新して別の UUID を選んでください。({ $code })

library-common-not-retirable = このジョブはまだ実行または復旧できます。退役できるのは、ワーカーがなく完了またはキャンセル済みの記録だけです。({ $code })

library-common-not-in-library = 記録が現在のライブラリの絞り込み条件から外れています。現在の状態を確認してください。({ $code })

library-common-invalid-path = このローカルの場所には対応していません。絶対パスと種類を確認してください。({ $code })

library-common-missing = ファイルまたはディレクトリを利用できません。元の場所に戻すか、保存先を確認してください。({ $code })

library-common-access-denied = この場所にアクセスできません。もう一度操作を要求する前に権限を確認してください。({ $code })

library-common-artifact-unavailable = 場所を確認できませんでした。ファイルとそのディレクトリを確認してください。({ $code })

library-common-artifact-changed = 現在の対象が変わっています。開く前に確認してください。内容は検証していません。({ $code })

library-common-not-published = 公開済みファイルを特定できる情報が不足しています。ディレクトリを開く操作は別に行えます。({ $code })

library-common-local-busy = ローカル操作の結果を待っています。操作を繰り返さずにお待ちください。({ $code })

library-common-local-unavailable = ローカルワーカーを使用できません。開くリクエストがすでに送信された可能性があります。自動的に再試行しないでください。({ $code })

library-common-local-unsupported = このプラットフォームでは OS による起動を検証できていません。起動せずに調べるか、詳細に表示される場所を使用してください。({ $code })

library-common-local-rejected = システムが操作を受け付けませんでした。再度要求する前に場所を確認してください。({ $code })

library-common-local-service-unavailable = この操作のデスクトップサービスを使用できません。セッションのデスクトップポータルまたはファイルマネージャーを確認してください。({ $code })

library-common-local-cancelled = デスクトップポータルがリクエストをキャンセルしました。ファイルまたはディレクトリを開きたい場合に限り、もう一度要求してください。({ $code })

library-common-local-outcome-unknown = デスクトップからの確認を受信できませんでした。再度要求する前にアプリが開いたか確かめてください。Liquid は自動再試行しません。({ $code })

library-common-public-diagnostic = { $guidance }
    公開メッセージ: { $message }
    公開操作: { $action }
    { $notice }

library-common-completed = 完了

library-common-history = 履歴

library-common-date-not-recorded = 日付の記録なし

library-common-date-unavailable = 対応範囲外の日付

library-common-recorded-utc = { $date } UTC

library-common-open-file = ファイルを開く

library-common-reveal-file = ファイルの場所を表示

library-common-open-directory = ディレクトリを開く

library-common-probe = 開かずに調べる

library-common-dispatch = システムに送信

library-common-validated = アプリを開かずに確認しました。内容は検証していません。

library-common-submitted = システムに送信しました。起動は未確認で、内容は検証していません。

library-common-receipt = 記録を退役させました: { $id } r{ $previous } → r{ $revision }、連番 { $sequence }

library-common-receipt-scope = 実行可能なジョブや場所を含まない操作の受領記録です。表示してもダウンロードやアプリの起動は行いません。

library-common-local-result = ローカル操作: { $id } r{ $revision }、{ $action }、{ $mode }

library-cli-page = ライブラリ r{ $revision }: { $first }～{ $last } / { $total }

library-cli-row = { $id } | { $state } | { $name }

library-cli-older = 古い記録へのカーソル: { $cursor }

library-cli-newer = 新しい記録へのカーソル: { $cursor }

library-cli-transport = 応答を確認できませんでした。再試行の前に同じ範囲を更新してください。技術診断: { $detail }

library-cli-local-pending = ローカル操作の結果は未確認です。すでにシステムに送信された可能性があります。自動的に再試行しないでください。

library-cli-artifact-target = 観測時の場所: { $id } r{ $revision }: { $path }

library-cli-help-about = ライブラリと履歴を検索し、ローカル操作を明示的に要求します。

library-cli-help-list = 完了したファイルを表示します。--history を指定するとキャンセル、失敗、中断したジョブも表示します。

library-cli-help-inspect = ファイルを開かずに記録または退役時の受領記録を確認します。

library-cli-help-retire = 記録だけを退役させます。ファイルと受理時の識別情報は保持されます。

library-cli-help-open = 公開済みファイルを開くよう要求します。--probe は確認のみ行います。

library-cli-help-locate = 公開済みファイルの場所を表示するよう要求します。--probe は確認のみ行います。

library-cli-help-open-directory = ファイル自体を開く操作とは別に、保存先ディレクトリを開くよう要求します。

library-cli-help-id = 記録の正確な UUID。

library-cli-help-revision = 明示的に指定する観測済みリビジョン。自動置換されません。

library-cli-help-history = キャンセル、失敗、中断した記録を含めます。

library-cli-help-search = 名前または完全な UUID。退役済みの UUID は技術的な受領記録だけを返します。

library-cli-help-limit = ページサイズは 1～32 件です。

library-cli-help-cursor = ライブラリが返した古い記録用または新しい記録用の JSON カーソル。検索条件、フィルター、ページサイズを保持します。

library-cli-help-probe = アプリを開かずに確認します。ファイルの内容は検証しません。

library-gui-finish-pending = 別の受領記録を確認する前に、保留中の操作を完了するか、現在の確認画面で記録を保持してください。

library-gui-reconnected = 再接続しました。別の操作を行う前にライブラリを更新してください。検索条件、確認内容、位置は保持されています。

library-gui-retired = 記録を退役させました。完成ファイルと部分ファイルは保持されています。結果を更新して続けてください。

library-gui-unknown-size = サイズ不明

library-gui-record = ライブラリの記録

library-gui-back-results = 結果に戻る

library-gui-receipt-limit = この受領記録は操作の識別情報を保持します。実行可能なジョブやファイルの場所は含みません。表示しても新たなダウンロードは開始されません。

library-gui-select-record = 記録を選んでください。

library-gui-unknown = 不明

library-gui-integrity-history = 公開時と整合性の記録は過去のものです。現在のファイルを調べると識別情報とサイズを確認します。内容の再計算や検証は行いません。

library-gui-open-file = ファイルを開く

library-gui-reveal-file = ファイルの場所を表示

library-gui-probe-file = 識別情報とサイズを確認

library-gui-open-directory = 保存先フォルダー

library-gui-retire = 記録を退役させる…

library-gui-confirm-retirement = 記録の退役を確定

library-gui-retirement-scope = 完成ファイルと部分ファイルを保持します。元のバッチの操作予定、受領記録、受理済みキーも保持されます。WAL や以前のバックアップからの安全な消去は行いません。

library-gui-retire-keep-files = ファイルを保持してこの記録を退役させる

library-gui-keep-record = 記録を保持

library-gui-verification-none = 外部参照値が指定されていません。ローカルで算出した指紋だけでは真正性を証明できません。

library-gui-verification-pending = 過去の参照値との照合は完了していません。

library-gui-verification-matched = 公開時に指定の参照値と一致しました。現在の内容や真正性までは証明しません。

library-gui-verification-mismatch = 参照値と一致しなかったため、検証済みの完成ファイルとしては公開されませんでした。

library-gui-file-validated-directory = 保存先フォルダーを確認しました。ファイルの内容は検証しておらず、起動要求もシステムに送信していません。

library-gui-file-validated = 現在の識別情報とサイズを確認しました。内容は検証しておらず、起動要求もシステムに送信していません。

library-gui-file-submitted = システムが明示的な要求を受理しました。アプリがファイルを開いたか、場所を表示したかは未確認です。内容は検証していません。

library-gui-workspace = ライブラリ

library-gui-heading = ライブラリと履歴

library-gui-search-label = 名前または UUID で検索 (最大 256 バイト)

library-gui-refresh = 更新

library-gui-search-help = 名前または完全な UUID を入力し、Enter または「更新」を押してください。退役済みの UUID は受領記録だけを表示します。1 ページ最大 32 件。履歴に日付がなければ未記録と表示します。

library-gui-query-draft = 編集した検索条件は、この結果にまだ適用されていません。

library-gui-catalog-stale = 最後に確認した結果か、すでに変更された結果を表示しています。先頭ページから更新してください。有効な応答を受け取るまで検索条件と位置は保持されます。

library-gui-local-pending = ローカル操作の結果待ちです。待機中に別の起動要求は送信しません。

library-gui-command-pending = デーモンの応答を待っています。検索条件と選択した記録は保持されています。

library-gui-local-slow = システムの応答に時間がかかっています。操作は保留中です。別のセクションに移動してもキャンセルや再送は行いません。

library-gui-results = ライブラリの検索結果

library-gui-empty = 一致する記録がありません。フィルターまたは検索条件を変えて更新してください。

library-gui-receipt-help = 技術的な受領記録です。実行可能なジョブやファイルの場所は保持していません。別の記録を確認するには検索条件を変更してください。

library-gui-first = 先頭ページ

library-gui-previous = 前へ

library-gui-next = 次へ

library-gui-file-scope = ローカルの応答が要求した操作と一致しません。起動を自動で繰り返さずに結果を確認してください。

library-gui-page-scope = ライブラリの応答が検索条件とページ範囲に一致しません。先頭ページを更新してください。以前の結果は保持されています。

library-gui-retirement-scope-error = 受領記録が確定した記録と一致しません。次の退役を決める前に、その UUID を確認してください。

library-gui-artifact-scope = 返された対象が選択した記録と一致しません。別のローカル操作を行う前にライブラリを更新してください。

library-gui-unavailable = まだ結果を読み取っていません。デーモンに接続して「更新」を選んでください。

library-gui-page-empty = 0 / { $total } · r{ $revision }

library-gui-page-range = { $first }–{ $last } / { $total } · r{ $revision }

library-gui-row-title = { $name } · { $state } · { $size }

library-gui-record-identity = { $name } · { $id } r{ $revision }

library-gui-retirement-identity = 記録「{ $name }」を退役させる · { $id } r{ $revision }

library-gui-history-order = 履歴順: { $order } · { $date }

library-gui-value = { $value }

library-gui-destination = 保存先: { $path }

library-gui-recorded-size = 記録されたサイズ: { $size }

library-gui-hash-completion = 完了時の SHA-256: { $hash }

library-gui-hash-reference = SHA-256 参照値: { $hash }

library-gui-receipt = 退役済み記録 · { $id } · r{ $previous } → r{ $revision } · 受領番号 { $sequence }

library-tui-help-pending = 操作の結果待ち。重複して実行しません
    Ctrl+C/q クライアント終了。OS での操作は続行

library-tui-help-search = Enter 名前または UUID を検索  Esc 入力を保持
    入力中の h とコンマは文字として扱います

library-tui-help-list = / 検索  t フィルター  n 古い項目  b 新しい項目
    Enter 詳細  o 開く  f 場所  d フォルダー  x 退役
    r 先頭を更新  Esc 戻る  , 設定

library-tui-help-receipt = / 名前または UUID を検索  r 更新  t フィルター
    ↑/↓ スクロール  Esc 戻る  , 設定
    操作の受領記録。読み取り専用

library-tui-help-inspect = ↑/↓ スクロール  o 開く  f 場所  d フォルダー
    x 退役  r 更新  Esc ライブラリ  , 設定

library-tui-help-retire = x 記録の退役を確定
    Esc/Enter 記録を保持  ↑/↓ スクロール

library-tui-help-local = Tab モード/送信/戻る  Space モード変更
    ↑/↓ 詳細  Enter 選択  Esc 戻る

library-tui-help-diagnostic = ↑/↓ スクロール  v/Esc/Enter 適用せず戻る

library-tui-diagnostic-title = ライブラリの診断。表示中の内容は保持されています

library-tui-diagnostic-open = v 現在の内容を保持して診断の全文を表示

library-tui-search-label = 名前または UUID で検索

library-tui-query = { $filter } | { $search }

library-tui-draft-search = 検索の下書き: { $search }{ $cursor }

library-tui-page-range = r{ $revision } { $first }～{ $last } / { $total } 件{ $stale }

library-tui-refresh-required = (更新が必要)

library-tui-no-records = 一致する記録がありません。t でフィルターを変更できます。

library-tui-loading = ライブラリの記録を読み込み中…

library-tui-record-retired = 退役済みの記録

library-tui-receipt-revisions = リビジョン r{ $previous } → r{ $revision }

library-tui-receipt-sequence = 受領記録の連番: { $sequence }

library-tui-receipt-identity = この受領記録は受理された操作の識別情報を保持します。

library-tui-receipt-no-location = 実行可能なジョブやファイルの場所は含みません。

library-tui-receipt-no-effects = 表示してもダウンロードやアプリの起動は行いません。

library-tui-receipt-other-query = 別の記録を確認するには、名前または完全な UUID で検索してください。

library-tui-bytes = 受信済みバイト: { $received } · 合計バイト: { $total }

library-tui-unknown = 不明

library-tui-history-order = 履歴の通番 { $ordinal }、日付 { $date }

library-tui-historical-evidence = 公開時の状態とハッシュは過去の記録です。

library-tui-action-identity-check = 明示的に操作したときに現在の存在と識別情報を確認します。

library-tui-no-content-recheck = ファイルを開く操作や検査では内容を再検証しません。

library-tui-local-hash = ローカル SHA256: { $hash }

library-tui-reference-hash = 参照 SHA256: { $hash }

library-tui-unavailable = 取得不可

library-tui-not-supplied = 指定なし

library-tui-verification = 過去の検証結果: { $verification }

library-tui-retire-title = ライブラリの記録を退役させますか？

library-tui-retire-file-kept = ダウンロードしたファイルは保持されます。

library-tui-retire-keys-kept = 受理済みのバッチ行とリクエストの識別情報は保持されます。

library-tui-retire-no-erasure = 安全な消去ではありません。以前のバックアップや WAL に履歴が残る場合があります。

library-tui-retire-confirm = [ x この記録を退役させる ]

library-tui-retire-back = Esc/Enter で記録を保持します。

library-tui-local-identity = ファイル操作では記録済みの識別情報を照合します。

library-tui-local-unverified = 現在の内容は検証しません。

library-tui-local-mode = モード: { $mode }

library-tui-probe-submit = [ 調べるだけ。アプリを開かない ]

library-tui-dispatch-submit = [ システムに送信 ]

library-tui-local-back = [ 記録を保持して戻る ]

library-tui-probe-result = アプリを開かずに確認しました。現在の内容は検証していません。

library-tui-dispatch-result = システムに送信しました。起動は未確認で、現在の内容は検証していません。

library-tui-local-delayed = ローカル操作が遅れています。すでに送信された可能性があるため、操作を繰り返さずにお待ちください。

library-tui-retired-notice = 記録を退役させました: { $id } r{ $revision }。ファイルは保持されています。先頭ページを更新してください。

library-tui-page-mismatch = ライブラリのページ応答が予期した内容と異なります。先頭ページを更新してください

library-tui-retirement-mismatch = 退役時の受領記録が予期した内容と異なります。対象範囲を保持し、再試行前に確認してください

library-tui-target-mismatch = ファイルの対象が予期したものと異なります。ライブラリの記録を更新してください

library-tui-local-mismatch = ローカル操作の結果が予期した内容と異なります。別の操作を行う前に確認してください

library-tui-no-published-file = 過去の識別情報で特定できる公開済みファイルがありません。保存先フォルダーは別の操作 (d) で開けます。

library-tui-search-limit = 検索語は制御文字を含まない 256 バイト以内で入力してください

library-tui-cannot-retire = ワーカーがなく、完了またはキャンセル済みの記録だけを退役させられます。復旧可能なジョブは先にキャンセルしてください。

library-tui-technical = 操作を完了できませんでした。現在の範囲を保持し、確認してから再試行してください。技術情報 (一部省略の場合あり): { $detail }

library-cli-cursor-too-long = カーソルが 1024 バイトを超えています。ライブラリが返した JSON カーソルを使用してください。

library-cli-cursor-invalid = ライブラリが返した JSON カーソルを使い、検索条件、フィルター、サイズを保持してください。

library-common-diagnostic-scroll = ↑/↓ スクロール | F5 同じ UUID を確認 | Esc 戻る

library-gui-archive-empty = 完了したダウンロードがここに表示されます。

library-gui-history-empty = ダウンロード履歴はまだありません。
