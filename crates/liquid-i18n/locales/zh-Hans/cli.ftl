## Cli. Missing translations use the English catalog.

cli-cmd-profiles = 管理新接收任务使用的传输配置。

cli-cmd-profiles-list = 列出已保存的传输配置。

cli-cmd-profiles-inspect = 查看传输配置的字段和修订版本。

cli-cmd-profiles-create = 创建可重复使用的传输配置。

cli-cmd-profiles-edit = 修改配置中的指定字段。已接收任务的选项保持不变。

cli-cmd-profiles-remove = 按指定的 UUID 和修订版本移除配置。

cli-cmd-transfer-defaults = 查看和更改供任务继承的默认传输设置。

cli-cmd-transfer-defaults-get = 查看当前的默认传输设置及其修订版本。

cli-cmd-transfer-defaults-set = 更新指定的默认传输设置。

cli-cmd-options = 预览、应用或重置已停止任务的选项。

cli-cmd-options-preview = 预览实际生效的选项及其来源，保留任务原状。

cli-cmd-options-apply = 对所查看的任务修订版本应用更改。

cli-cmd-options-reset = 从当前配置重新应用指定字段。若不指定字段，任务保持原状。

cli-cmd-links = 准备、检查并接收一批链接。

cli-cmd-links-create = 准备一个可持久保存的批次，暂不下载。最多读取八个 UTF-8 文件，或用 - 从标准输入读取。

cli-cmd-links-list = 列出保存在此配置中的批次。

cli-cmd-links-inspect = 检查各条目、选择情况、判定重复的依据及已隐去敏感信息的结果。

cli-cmd-links-queue = 更改待处理行的队列和选项。已接收行对应的任务保持不变。

cli-cmd-links-edit = 修改目标位置或提供新 URL，不显示旧 URL。

cli-cmd-links-select = 按 ID 选中行或取消选择。使用 --all 可作用于刚查看的整批条目。

cli-cmd-links-submit = 接收选中的行。使用 --hold 保存并等待，或使用 --start 开始传输。

cli-cmd-links-remove = 移除批次的元数据，保留其中的任务和文件。

cli-cmd-replace-source = 更换来源并从头开始，保留部分下载的文件和 SHA-256 参考值。

cli-cmd-renew-source = 重新验证资源表示与原先相同后，使用更新的链接续传。

cli-cmd-policy = 修改已停止或排队中的任务的指定策略字段。

cli-cmd-mirrors = 替换备用来源，最多四个。不提供 URL 将清空列表。

cli-cmd-limits = 查看和更改此配置共享的限制。

cli-cmd-limits-show = 查看此配置的资源和速率限制。

cli-cmd-limits-set = 应用指定限制，保留未指定字段的值。

cli-cmd-storage = 按类别查看或更改逻辑存储配额。

cli-cmd-storage-quotas = 管理此配置的元数据限额和预留空间。

cli-cmd-storage-quotas-show = 查看逻辑配额、已用字节数和预留空间。

cli-cmd-storage-quotas-set = 更新按字节计算的逻辑配额。降低配额会保留已有的预留空间。

cli-cmd-events = 以 NDJSON 格式跟踪已持久保存的更改，游标过期后重新同步。

cli-cmd-daemon-stop = 请求此配置的守护进程有序退出。

cli-cmd-tui = 打开包含下载、链接、队列、文件库、设置和自动化的交互式终端界面。

cli-arg-id = 要查看或更改的记录的 UUID。

cli-arg-batch = 已检查批次的 UUID。

cli-arg-revision = 查看记录时的修订版本。发生冲突后，请重新读取当前版本。

cli-arg-name = 客户端中显示的名称。

cli-arg-directory = 新接收任务的目标目录。

cli-arg-queue = 目标队列的 UUID。

cli-arg-links-create-inherit-directory = 使用队列目录，并在准备批次时保存继承的选项。

cli-arg-links-queue-inherit-directory = 替换每一待处理行的目录，包括已编辑的行；保留原文件名。

cli-arg-inputs = UTF-8 链接文件的路径。单独使用 - 可从标准输入读取。

cli-arg-output = 目标文件的路径。

cli-arg-url = 资源的 HTTP 或 HTTPS URL。

cli-arg-urls = 最多四个 URL，其来源须能验证为等价。

cli-arg-inherit-name = 在继承的目录中使用此文件名。

cli-arg-options-reset-mode = 重新应用当前配置的传输模式。

cli-arg-options-reset-streams = 重新应用当前配置的并发流数限制。

cli-arg-options-reset-rate = 重新应用当前配置的速率设置。

cli-arg-transfer-defaults-set-no-directory = 清除此配置的默认目录。

cli-arg-jobs-control-action = 要对所选项检查或应用的操作。

cli-arg-jobs-list-state = 按任务状态筛选。

cli-arg-jobs-list-search = 按原文搜索名称或 UUID，最多 256 字节。

cli-arg-jobs-list-queue = 按队列 UUID 筛选。省略时包含所有队列。

cli-arg-jobs-list-limit = 每页最多显示的记录数，取值为 1 至 32。

cli-arg-jobs-list-cursor = 上一页返回的 JSON 游标。请保持筛选条件、搜索词、队列和每页记录数不变。

cli-arg-row = 批次中的行 ID。

cli-arg-links-select-value = 选择 yes 以选中这些行，或选择 no 以取消选择。

cli-arg-links-select-rows = 刚查看的行 ID，以逗号分隔。

cli-arg-links-select-all = 将选择操作应用于刚查看的所有行。

cli-arg-links-submit-hold = 保存选中的任务，暂不开始传输。

cli-arg-links-submit-start = 开始传输已接收的任务。

cli-arg-active-jobs = 此配置的活动任务数上限，取值为 1 至 64，初始值为 4。

cli-arg-global-streams = 此配置允许的最大并发流数。

cli-arg-host-streams = 每个主机允许的最大并发流数。

cli-arg-volume-writers = 每个卷允许的最大并发写入者数。

cli-arg-global-rate = 有效载荷的全局速率上限，单位为字节/秒。使用 0 可清除此限制。

cli-arg-host-rate = 每个主机的有效载荷速率上限，单位为字节/秒。使用 0 可清除此限制。

cli-arg-job-json-bytes = 序列化任务记录的配额，单位为字节。

cli-arg-metadata-bytes = 辅助元数据的配额，单位为字节。

cli-arg-ledger-bytes = 用于记录已持久写入区间的配额，单位为字节。

cli-arg-event-bytes = 已保留事件的配额，单位为字节。

cli-arg-events-after = 上一个已处理事件的序列号。

cli-arg-events-format = 事件输出格式为 ndjson。

cli-arg-events-once = 读取一次后退出。

cli-arg-tui-ascii = 使用 ASCII 字符和标签。

cli-arg-tui-screen-reader = 使用屏幕阅读器导航时，切换主视图后重新绘制整个视图。

cli-shell-usage = 用法：

cli-shell-commands = 命令

cli-shell-arguments = 参数

cli-shell-options = 选项

cli-shell-help = 显示帮助。

cli-shell-version = 显示版本。

cli-shell-help-command = 显示指定命令的帮助。

cli-shell-default = [默认值：{ $values }]

cli-shell-choices = [可用值：{ $values }]

cli-cmd-browser-plan = 预览针对此配置的浏览器本地消息宿主注册设置。

cli-cmd-browser-apply = 使用预览中返回的确切摘要注册宿主。

cli-cmd-browser-review-removal = 检查将从此配置移除的安装项的身份。

cli-cmd-browser-remove = 移除与已检查的 UUID 匹配的用户安装项。

cli-arg-intake = 已有浏览器下载目录的绝对路径。

cli-arg-browser-apply-plan = browser plan 针对这些设置返回的 SHA-256 摘要。

cli-arg-installation-id = browser review-removal 在此配置中返回的 UUID。

cli-input-preview-inherit = 使用 options apply/reset 预览并继承字段。
cli-input-choose-destination = 请选择明确指定的目标路径或继承的名称。
cli-input-queue-required = 请指定 --queue 以继承字段。
cli-input-output-required = 请指定 --output。
cli-input-runtime = 无法启动客户端运行环境。
cli-input-destination-file = 请指定目标文件。
cli-input-current-directory = 无法确定当前目录。
cli-input-hash = SHA-256 无效。
cli-input-resource-unavailable = 资源不可用。
cli-input-changed-resource = HTTP 资源或预期的 SHA-256 已更改。请重新核对解析结果。
cli-input-changed-preview = 预览已更改。请核对新的扫描结果。
cli-input-selection-index = 选择无效。请使用从 1 开始的正整数索引。
cli-input-duplicate-index = 选择重复。每个索引只能出现一次。
cli-input-unknown-index = 未知索引。请从当前预览中选择索引。

cli-parse-unknown-option = 无法识别此参数。

cli-parse-unknown-command = 无法识别此子命令。

cli-parse-command-required = 请选择子命令。

cli-parse-required = 请提供必需的参数。

cli-parse-conflict = 这些参数不能同时使用。

cli-parse-value = 请检查此参数的值和输入项数。

cli-parse-suggestion = 你想使用 { $option } 吗？

cli-parse-help = 在此命令后加上 --help 可查看选项及其允许的值。

cli-cmd-appearance = 查看或修改此配置的列表密度和关闭确认设置。
cli-arg-appearance-compact = 在桌面和终端中使用紧凑列表。
cli-arg-appearance-confirm-exit = 有传输任务时在关闭前询问。
cli-appearance-conflict = 其他客户端已修改这些设置。请检查当前值后重新保存。
cli-appearance-toggle = Tab 选择   Enter / 空格 切换
