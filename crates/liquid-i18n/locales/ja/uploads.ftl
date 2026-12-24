## Uploads. Missing translations use the English catalog.

tools-uploads-op-destinations = アップロード先

tools-uploads-op-add-destination = アップロード先を設定

tools-uploads-op-remove-destination = アップロード先を削除

tools-uploads-op-start = ローカルファイルをアップロード

tools-uploads-op-jobs = アップロードのステージ

tools-uploads-op-status = アップロードの詳細を表示

tools-uploads-op-pause = アップロードを一時停止

tools-uploads-op-resume = アップロードを再開

tools-uploads-op-abort = キャンセルしてリモートの一時データを削除

tools-uploads-op-confirm-remote = 結果が不明な MOVE を検証して反映

tools-uploads-op-retire = ファイルを保持して記録を削除

tools-uploads-op-publish-link = 一時的な共有用コピーを作成

tools-uploads-op-links = 共有リンク

tools-uploads-op-reveal-link = 所持者がアクセスできるリンクを表示

tools-uploads-op-revoke-link = リンクを失効させて共有用コピーを削除

tools-uploads-field-request-id = リクエスト ID（任意）

tools-uploads-field-label = アップロード先の名前

tools-uploads-field-backend = ストレージプロトコル

tools-uploads-field-base = 既存の S3 バケットまたは WebDAV コレクションの URL

tools-uploads-field-account = そのオリジンで認証済みのアカウントの UUID

tools-uploads-field-username = WebDAV のユーザー名または S3 のアクセスキー ID

tools-uploads-field-region = S3 リージョン（S3 のみ）

tools-uploads-field-allow-links = 失効可能な S3 リンクを許可

tools-uploads-field-source = ローカルファイル

tools-uploads-field-key = 相対オブジェクトキー

tools-uploads-field-sha256 = 照合用の SHA-256（任意）

tools-uploads-field-id = 識別子

tools-uploads-field-destination = アップロード先 ID

tools-uploads-field-expires-seconds = 有効期間（60～86400 秒）

tools-uploads-no-items = 記録はありません

tools-uploads-total = 転送元のバイト数

tools-uploads-checkpoint = 再開に使えるバイト数

tools-uploads-verified = リモートから読み戻して SHA-256 を検証済み

tools-uploads-original-kept = ローカルファイルを保持しました

tools-uploads-state = 状態

tools-uploads-expiry = 有効期限（Unix 時刻、UTC 秒）

tools-uploads-copy-url = 非公開のアクセス URL

tools-uploads-upload = アップロード

tools-uploads-queued = 待機中

tools-uploads-running = 実行中

tools-uploads-paused = 一時停止中

tools-uploads-interrupted = 中断

tools-uploads-failed = 失敗

tools-uploads-abort-pending = 一時データの削除待ち

tools-uploads-cancelled = キャンセル済み

tools-uploads-complete = 完了

tools-uploads-active = 有効

tools-uploads-revoking = 失効処理中

tools-uploads-revoked = 失効済み

tools-uploads-preparing = 準備中

tools-uploads-expired = 期限切れ

tools-uploads-recovery-ambiguous = リモートオブジェクトのキーを確認してください。WebDAV MOVE の応答を受け取れなかった場合は、公開済みのオブジェクトを読み戻して結果を確認します。S3 アップロードの ID が不明な場合は、未完了のアップロードを確認してください。

tools-uploads-recovery-auth = このオリジンに対してアカウントを認証し、読み取り権限と書き込み権限を確認してください。

tools-uploads-recovery-busy = ステージを確認し、リソースを利用できるようになったら再開してください。

tools-uploads-recovery-changed = 転送元またはリモートから読み戻した内容が変わりました。両方のコピーと照合用の SHA-256 を確認してください。

tools-uploads-recovery-cleanup = バックエンド上の一時オブジェクトまたはマルチパートセッションを確認してください。そこで削除してからもう一度キャンセルし、削除が完了したことを確認してください。

tools-uploads-recovery-conflict = 既存のオブジェクトと関連ステージを確認してください。両方のファイルを保持するには別のキーを使ってください。

tools-uploads-recovery-config = エンドポイント、アカウント、相対オブジェクトキー、リージョン、照合用の SHA-256 を確認してください。

tools-uploads-recovery-limit = 続行する前に 2 GiB 以下の転送元を選ぶか、終了済みの記録を削除してください。

tools-uploads-recovery-links = 失効可能なリンクには、検証済みのアップロードと、この機能を有効にした非公開の S3 転送先が必要です。コピー、読み取り、削除の権限も必要です。

tools-uploads-recovery-expiry = リンクは無効または期限切れです。アクセスを再度許可するには新しいリンクを作成してください。

tools-uploads-recovery-local = 転送元が絶対パスで指定された読み取り可能な通常ファイルであることを確認してください。

tools-uploads-recovery-missing = プロファイルのアップロード先、ステージ、リンクを更新してください。

tools-uploads-recovery-network = サーバーを確認し、最後に永続化された受領記録から同じステージを再開してください。

tools-uploads-recovery-quota = サイズ、容量制限、またはリクエスト頻度を理由に転送先が要求を拒否しました。空き容量を増やすか、しばらく待ってから再開してください。

tools-uploads-recovery-storage = プロファイルを保持し、ローカルの空き容量、アクセス権、データベースのバージョンを確認してください。

tools-uploads-recovery-redirect = バックエンドの最終 URL を使い、そのオリジンを認証してから再開してください。
