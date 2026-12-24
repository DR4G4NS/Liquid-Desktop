## Workflows. Missing translations use the English catalog.

tools-workflows-op-rules = 已配置的规则

tools-workflows-op-rule = 查看规则

tools-workflows-op-preview-extract = 准备解压规则

tools-workflows-op-preview-command = 准备下载完成后执行的命令

tools-workflows-op-preview = 编辑并预览工作流

tools-workflows-op-save = 确认已检查的规则

tools-workflows-op-apply = 应用于已发布的文件

tools-workflows-op-runs = 工作流执行记录

tools-workflows-op-inspect = 查看执行详情

tools-workflows-op-password = 提供压缩文件密码

tools-workflows-op-decide = 确认阶段结果

tools-workflows-field-rule = 规则 ID（字母、数字和连字符）

tools-workflows-field-revision = 已查看的修订版本（0 表示创建）

tools-workflows-field-enabled = 确认时启用规则

tools-workflows-field-suffix = 文件后缀或 *

tools-workflows-field-origin = 完整源站地址，例如 https://example.org

tools-workflows-field-directory = 完全匹配的源目录

tools-workflows-field-queue = 队列 UUID（请指定目录、源站或队列）

tools-workflows-field-sample = 用于测试的已发布文件 UUID（可选）

tools-workflows-field-extract-to = 用于存放解压文件的已有父目录

tools-workflows-field-parts = 分卷文件数（从 .001 开始）

tools-workflows-field-max-files = 最多可解压的条目数

tools-workflows-field-max-bytes = 解压后的最大字节数

tools-workflows-field-program = 受信任的可执行文件（绝对路径）

tools-workflows-field-arguments = JSON 参数列表。将 file、name、sha256 或 extracted 放在花括号中

tools-workflows-field-timeout = 命令超时时间（秒）

tools-workflows-field-destination = 上传目标 UUID（可选）

tools-workflows-field-object-key = 远端对象键

tools-workflows-field-webhook = 最终通知 Webhook 的 UUID（可选）

tools-workflows-field-review = 预览摘要

tools-workflows-field-artifact = 已发布文件的 UUID

tools-workflows-field-before = 上一页的游标（可选）

tools-workflows-field-run = 本次执行的 UUID

tools-workflows-field-password = 仅使用一次的密码

tools-workflows-field-decision = 对已产生效果的处理决定

tools-workflows-state-queued = 排队中

tools-workflows-state-running = 正在处理

tools-workflows-state-parts = 等待分卷发布

tools-workflows-state-password = 需要压缩文件密码

tools-workflows-state-delivery = 等待确认目标

tools-workflows-state-failed = 阶段执行失败。已保留下载的文件。

tools-workflows-state-unknown = 结果未知。请确认实际产生的效果，再决定是否重试。

tools-workflows-state-completed = 各阶段已完成

tools-workflows-state-aborted = 用户已停止后续阶段

tools-workflows-phase-extract = 解压

tools-workflows-phase-command = 执行命令

tools-workflows-phase-upload = 上传文件

tools-workflows-phase-notify = 发送通知

tools-workflows-on = 已启用规则

tools-workflows-off = 已禁用规则

tools-workflows-no-rules = 暂无规则。请准备一条规则并检查其效果。

tools-workflows-no-runs = 暂无工作流执行记录

tools-workflows-match = 测试文件符合此范围。

tools-workflows-miss = 测试文件不在此范围内。

tools-workflows-edit = 编辑此规则

tools-workflows-more = 查看更早的执行记录

tools-workflows-refresh = 刷新状态

tools-workflows-retry = 重试此阶段

tools-workflows-accept = 核实效果后接受结果

tools-workflows-abort = 停止剩余阶段

tools-workflows-line-rule = 规则 · { $value }

tools-workflows-line-revision = 修订版本 · { $value }

tools-workflows-line-suffix = 后缀 · { $value }

tools-workflows-line-origin = 源站 · { $value }

tools-workflows-line-dir = 源目录 · { $value }

tools-workflows-line-queue = 队列 · { $value }

tools-workflows-line-target = 解压目录 · { $value }

tools-workflows-line-parts = 分卷 · { $value }

tools-workflows-line-files = 最大条目数 · { $value }

tools-workflows-line-bytes = 最大字节数 · { $value }

tools-workflows-line-program = 可执行文件 · { $value }

tools-workflows-line-args = 参数 · { $value }

tools-workflows-line-time = 超时时间（秒）· { $value }

tools-workflows-line-pin = 可执行文件的 SHA-256 · { $value }

tools-workflows-line-destination = 上传目标 · { $value }

tools-workflows-line-key = 远端对象 · { $value }

tools-workflows-line-hook = Webhook · { $value }

tools-workflows-line-stages = 顺序 · { $value }

tools-workflows-line-review = 预览摘要 · { $value }

tools-workflows-line-run = 执行记录 · { $value }

tools-workflows-line-artifact = 产物 · { $value }

tools-workflows-line-stage = 阶段 · { $value }

tools-workflows-line-code = 原因 · { $value }

tools-workflows-op-prune = 清理已结束的工作流历史记录

tools-workflows-field-keep-days = 保留天数。更早的排队发布操作将跳过自动化

tools-workflows-line-pruned-runs = 已移除的结束记录 · { $value }

tools-workflows-line-pruned-artifacts = 已移除的产物引用 · { $value }

tools-workflows-line-cutoff = 自动化截止时间（Unix 毫秒）· { $value }

tools-workflows-op-artifacts = 已发布的文件

tools-workflows-no-artifacts = 没有已发布的文件

tools-workflows-line-source = 已发布的文件 · { $value }

tools-workflows-line-sha = SHA-256 · { $value }

tools-workflows-preview-sample = 用于预览的文件 · { $value }

tools-workflows-apply-sample = 应用对象 · { $value }

tools-workflows-select-artifact = 选择已发布的文件
