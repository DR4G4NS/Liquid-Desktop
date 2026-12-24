## Files. Missing translations use the English catalog.

tools-files-list = 文件传输

tools-files-start = 通过 FTP、FTPS 或 SFTP 下载文件

tools-files-status = 查看任务详情

tools-files-pause = 暂停并将部分文件刷写到磁盘

tools-files-resume = 从已确认的检查点续传

tools-files-restart = 从头重新下载部分文件

tools-files-retire = 移除记录并保留文件

tools-files-capabilities = 检查可用的协议

tools-files-username = 服务器用户名（匿名 FTP 请留空）

tools-files-pin = SSH 服务器密钥的 SHA-256 指纹

tools-files-key = 本地 SSH 私钥（可选）

tools-files-ca = 受信任的 FTPS 证书颁发机构（可选）

tools-files-tls = FTPS 模式（隐式或显式）

tools-files-max = 此文件允许的最大字节数

tools-files-job = { $id } · { $protocol } · { $state } · 已确认 { $bytes } 字节

tools-files-queued = 排队中

tools-files-running = 正在传输

tools-files-paused = 已暂停

tools-files-interrupted = 已中断

tools-files-failed = 需要处理

tools-files-ready = 等待发布

tools-files-completed = 已完成

tools-files-empty = 此配置中没有文件传输任务。

tools-files-platform-available = 可以安全发布

tools-files-platform-pending = 此平台的发布操作尚待验证

tools-files-verified = SHA-256 与参考值一致

tools-files-calculated = 已在本地计算 SHA-256

tools-files-retired = 已移除记录

tools-files-partial = 部分文件已保留在磁盘上

tools-files-fix-input = 请检查协议、绝对路径、TLS 模式和授权字段。

tools-files-fix-host-pin-required = 请输入从 SSH 服务器管理员处获得的主机密钥 SHA-256 指纹。

tools-files-fix-login-required = 请提供用户名，并选择已授权的账户或本地私钥。

tools-files-fix-cleartext-credentials = 向回环地址以外的服务器传送密码时，请使用 FTPS 或 SFTP。

tools-files-fix-explicit-port = 请在 ftps:// URL 中指定 AUTH TLS 端口，通常为 21。

tools-files-fix-backend-unavailable = 请检查系统 curl 的版本，以及功能列表中提供的协议。

tools-files-fix-platform = 使用文件句柄发布前，需要在此平台完成验证。

tools-files-fix-peer-identity = 请通过独立渠道核对证书颁发机构、TLS 主机名或 SSH 主机密钥指纹。

tools-files-fix-tls = 请检查 FTPS 端口、隐式或显式模式，以及证书链。

tools-files-fix-authentication = 请先检查用户名、账户或私钥，再重试。

tools-files-fix-not-found = 请检查远程文件路径及远程用户的权限。

tools-files-fix-resume-unsupported = 服务器拒绝了续传偏移量。请检查部分文件后从头下载。

tools-files-fix-identity-changed = 部分文件或来源已更改。请核对校验值后重新下载。

tools-files-fix-restart-required = 请检查部分文件，然后从头下载以获取完整文件。

tools-files-fix-sha256-mismatch = 收到的文件与 SHA-256 参考值不匹配。请核对来源和摘要后重新下载。

tools-files-fix-output-exists = 请保留或移走现有文件。续传操作会重新尝试发布，无需再次传输文件内容。

tools-files-fix-publication-ready = 请选择续传以发布磁盘上已准备好的文件。

tools-files-fix-limit = 请检查本配置的字节配额、会话数和任务数。

tools-files-fix-storage = 请检查可用空间、权限和配置日志的完整性。

tools-files-fix-profile-version = 请更新 Liquid 以打开此版本的配置日志。

tools-files-fix-rate-changed = 速率限额已更改。请在新限额下续传；若任务缺少参考校验值，请从头下载。

tools-files-fix-id-conflict = 参数发生更改时，请使用新的请求 ID。

tools-files-fix-active = 请先暂停本次会话，再移除任务记录。

tools-files-fix-job-missing = 请查看此配置中的文件传输列表。

tools-files-fix-paused = 请检查任务的检查点，准备好后再续传。

tools-files-fix-transport = 从检查点续传前，请检查连接和服务器。
