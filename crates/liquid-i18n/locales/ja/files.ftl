## Files. Missing translations use the English catalog.

tools-files-list = ファイル転送

tools-files-start = FTP、FTPS、SFTP でファイルをダウンロード

tools-files-status = ジョブの詳細を表示

tools-files-pause = 一時停止して部分ファイルへの書き込みを完了

tools-files-resume = 確認済みのチェックポイントから再開

tools-files-restart = 部分ファイルを先頭から作り直す

tools-files-retire = ファイルを保持して記録を削除

tools-files-capabilities = 利用可能なプロトコルを確認

tools-files-username = サーバーのユーザー名（匿名 FTP は空欄）

tools-files-pin = SSH サーバーの SHA-256 フィンガープリント

tools-files-key = ローカルの SSH 秘密鍵（任意）

tools-files-ca = FTPS で信頼する CA（任意）

tools-files-tls = FTPS モード（implicit または explicit）

tools-files-max = このファイルの最大バイト数

tools-files-job = { $id } · { $protocol } · { $state } · 確定済み { $bytes } バイト

tools-files-queued = 待機中

tools-files-running = 転送中

tools-files-paused = 一時停止中

tools-files-interrupted = 中断

tools-files-failed = 対応が必要です

tools-files-ready = 公開待ち

tools-files-completed = 完了

tools-files-empty = このプロファイルにはファイル転送がありません。

tools-files-platform-available = 安全なファイル公開が利用可能

tools-files-platform-pending = このプラットフォームでのファイル公開は検証待ちです

tools-files-verified = 参照値と照合して SHA-256 を検証済み

tools-files-calculated = ローカルで SHA-256 を計算済み

tools-files-retired = 記録を削除しました

tools-files-partial = 部分ファイルをディスクに保持しました

tools-files-fix-input = プロトコル、絶対パス、TLS モード、認証項目を確認してください。

tools-files-fix-host-pin-required = SSH サーバーの管理者から入手したホスト鍵の SHA-256 フィンガープリントを入力してください。

tools-files-fix-login-required = ユーザー名と、認証済みのアカウントまたはローカルの秘密鍵を指定してください。

tools-files-fix-cleartext-credentials = ループバック以外にパスワードを送る場合は FTPS または SFTP を使ってください。

tools-files-fix-explicit-port = ftps:// URL に AUTH TLS のポートを指定してください。通常は 21 です。

tools-files-fix-backend-unavailable = システムの curl のバージョンと、機能一覧にある対応プロトコルを確認してください。

tools-files-fix-platform = ファイルハンドルを使った公開は、このプラットフォームでの検証が必要です。

tools-files-fix-peer-identity = 別の信頼できる経路で CA、TLS のホスト名、または SSH ホスト鍵のフィンガープリントを確認してください。

tools-files-fix-tls = FTPS のポート、implicit/explicit モード、証明書チェーンを確認してください。

tools-files-fix-authentication = 再試行の前にユーザー名、アカウント、秘密鍵を確認してください。

tools-files-fix-not-found = リモートのファイルパスと、そのサーバーでのユーザー権限を確認してください。

tools-files-fix-resume-unsupported = サーバーが再開位置を拒否しました。部分ファイルを確認し、先頭からやり直してください。

tools-files-fix-identity-changed = 部分ファイルまたは転送元が変更されました。やり直す前にチェックサムを確認してください。

tools-files-fix-restart-required = 部分ファイルを確認し、先頭からやり直して完全なファイルを取得してください。

tools-files-fix-sha256-mismatch = 受信したファイルが SHA-256 の参照値と一致しません。やり直す前に転送元とダイジェストを確認してください。

tools-files-fix-output-exists = 既存のファイルを保持するか移動してください。再開するとデータを再転送せずに公開を再試行します。

tools-files-fix-publication-ready = 再開すると、ディスクに準備済みのファイルを公開します。

tools-files-fix-limit = このプロファイルのバイト上限と、セッション数およびジョブ数を確認してください。

tools-files-fix-storage = 空き容量、アクセス権、プロファイルのジャーナルの整合性を確認してください。

tools-files-fix-profile-version = このバージョンのプロファイルジャーナルを開くには Liquid を更新してください。

tools-files-fix-rate-changed = 速度制限が変更されました。新しい上限で再開するか、照合用のチェックサムがないジョブは先頭からやり直してください。

tools-files-fix-id-conflict = 異なるパラメーターで要求する場合は、新しいリクエスト ID を使ってください。

tools-files-fix-active = ジョブの記録を削除する前に、このセッションを一時停止してください。

tools-files-fix-job-missing = このプロファイルのファイル転送一覧を確認してください。

tools-files-fix-paused = ジョブのチェックポイントを確認し、準備ができたら再開してください。

tools-files-fix-transport = チェックポイントから再開する前に、接続とサーバーを確認してください。
