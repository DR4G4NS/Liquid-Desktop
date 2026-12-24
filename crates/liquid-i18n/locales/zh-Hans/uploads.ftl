## Uploads. Missing translations use the English catalog.

tools-uploads-op-destinations = 上传目标

tools-uploads-op-add-destination = 配置目标

tools-uploads-op-remove-destination = 移除目标

tools-uploads-op-start = 上传本地文件

tools-uploads-op-jobs = 上传阶段

tools-uploads-op-status = 查看上传详情

tools-uploads-op-pause = 暂停上传

tools-uploads-op-resume = 继续上传

tools-uploads-op-abort = 取消并清理远端暂存数据

tools-uploads-op-confirm-remote = 核验并接受结果不确定的 MOVE 操作

tools-uploads-op-retire = 移除记录并保留文件

tools-uploads-op-publish-link = 创建临时共享副本

tools-uploads-op-links = 共享链接

tools-uploads-op-reveal-link = 显示持有者即可访问的链接

tools-uploads-op-revoke-link = 撤销链接并删除其副本

tools-uploads-field-request-id = 请求 ID（可选）

tools-uploads-field-label = 目标名称

tools-uploads-field-backend = 存储协议

tools-uploads-field-base = 已有 S3 存储桶或 WebDAV 集合的 URL

tools-uploads-field-account = 已获准访问该源站的账户 UUID

tools-uploads-field-username = WebDAV 用户名或 S3 访问密钥 ID

tools-uploads-field-region = S3 区域（仅限 S3）

tools-uploads-field-allow-links = 允许创建可撤销的 S3 链接

tools-uploads-field-source = 本地文件

tools-uploads-field-key = 相对对象键

tools-uploads-field-sha256 = 预期的 SHA-256（可选）

tools-uploads-field-id = 标识符

tools-uploads-field-destination = 目标 ID

tools-uploads-field-expires-seconds = 有效期（60–86400 秒）

tools-uploads-no-items = 没有记录

tools-uploads-total = 源文件字节数

tools-uploads-checkpoint = 可用于续传的字节数

tools-uploads-verified = 已回读远程对象并验证其 SHA-256

tools-uploads-original-kept = 本地文件已保留

tools-uploads-state = 状态

tools-uploads-expiry = 到期时间（Unix UTC 秒）

tools-uploads-copy-url = 私密访问 URL

tools-uploads-upload = 上传

tools-uploads-queued = 排队中

tools-uploads-running = 运行中

tools-uploads-paused = 已暂停

tools-uploads-interrupted = 已中断

tools-uploads-failed = 失败

tools-uploads-abort-pending = 等待清理

tools-uploads-cancelled = 已取消

tools-uploads-complete = 已完成

tools-uploads-active = 有效

tools-uploads-revoking = 撤销中

tools-uploads-revoked = 已撤销

tools-uploads-preparing = 准备中

tools-uploads-expired = 已过期

tools-uploads-recovery-ambiguous = 请检查远端对象键。若 WebDAV MOVE 的响应丢失，请回读已发布的对象以确认结果。若 S3 上传 ID 丢失，请检查尚未完成的上传。

tools-uploads-recovery-auth = 请授权此账户访问该源站，并检查读写权限。

tools-uploads-recovery-busy = 请检查该阶段，待资源可用后继续。

tools-uploads-recovery-changed = 源文件或从远端回读的内容发生了变化。请检查两个副本及预期的 SHA-256。

tools-uploads-recovery-cleanup = 请在存储服务中检查临时对象或分段上传会话。在服务端移除后，再次取消以确认清理完毕。

tools-uploads-recovery-conflict = 请检查已有对象及关联阶段。若要保留两个文件，请使用不同的对象键。

tools-uploads-recovery-config = 请检查服务端点、账户、相对对象键、区域和 SHA-256 参考值。

tools-uploads-recovery-limit = 请选择不超过 2 GiB 的源文件，或先移除已完成的记录再继续。

tools-uploads-recovery-links = 可撤销链接要求上传已通过验证，且私有 S3 目标已启用此功能并具有复制、读取和删除权限。

tools-uploads-recovery-expiry = 链接已停用或过期。请创建新链接以重新授权。

tools-uploads-recovery-local = 请使用绝对路径，并确认源文件是可读取的普通文件。

tools-uploads-recovery-missing = 请刷新此配置的目标、阶段和链接。

tools-uploads-recovery-network = 检查服务器后，从最近一次已持久保存的回执继续同一阶段。

tools-uploads-recovery-quota = 目标服务因大小、配额或请求频率限制拒绝了操作。请腾出空间或稍后继续。

tools-uploads-recovery-storage = 请保留此配置，检查本地可用空间、权限和数据库版本。

tools-uploads-recovery-redirect = 请使用存储服务的最终 URL 并授权该源站，然后继续。
