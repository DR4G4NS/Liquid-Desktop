## Configuration. Missing translations use the English catalog.

configuration-common-conflict = 配置已更改。请刷新修订版本并重新预览后再应用，草稿已保留。代码：{ $code }

configuration-common-preview-required = 请针对同一请求向守护进程获取并检查预览，然后再应用。代码：{ $code }

configuration-common-profile-unavailable = 配置文件已不可用。请保留草稿并检查当前配置文件列表，再另选一个。代码：{ $code }

configuration-common-profile-in-use = 有队列正在使用此配置文件。请先为这些队列选择其他方案，再移除它。代码：{ $code }

configuration-common-profile-capacity = 已达到配置文件或其历史记录的上限。请先检查保留的记录，再发起新请求。代码：{ $code }

configuration-common-invalid-profile = 请使用 1 至 128 字节且不含控制字符的名称，并为各字段指定有效选项。代码：{ $code }

configuration-common-directory = 请检查目录。须为已存在的绝对路径，最多 512 字节。若继承目标，则所选继承链中须有已配置的目录。代码：{ $code }

configuration-common-no-parent = 全局默认设置没有上级，请明确设置字段值。配置文件和队列均可继承。代码：{ $code }

configuration-common-job-busy = 请暂停任务，等写入完成后再更改选项。代码：{ $code }

configuration-common-destination-started = 此传输已有目标路径。请保留该路径，或发起新请求以下载到其他文件。代码：{ $code }

configuration-cli-directory = 目录：{ $value }（{ $origin }）

configuration-cli-input = { $message } 请检查参数后重试。代码：{ $code }

configuration-cli-invalid-directory = 目录无效

configuration-cli-invalid-destination = 目标无效

configuration-cli-profile-unavailable = 传输配置不可用

configuration-cli-no-parent = 全局默认值没有上一级可继承。

configuration-gui-another-draft-is-kept-and-shown-with-its-name-and = 还有另一份草稿，已显示其名称和标识。打开“配置文件”前，请先保存或明确放弃该草稿。

configuration-gui-apply-mismatch = 响应与所提交的任务及修订版本不符，应用操作尚未确认。请保留草稿并查看此 UUID。

configuration-gui-apply-this-preview = 应用本次预览

configuration-gui-back = 返回

configuration-gui-back-keep-edit = 返回并保留编辑

configuration-gui-check-custom-fields-and-the-absolute-directory-inherit-differs-from = 请检查自定义字段及目录的绝对路径。继承设置与明确不设自身上限或目录含义不同。

configuration-gui-configuration-saved-options-already-applied-to-jobs-and-batches-are = 配置已保存。已应用于任务和批次的选项会保留。

configuration-gui-confirm-removal = 确认移除

configuration-gui-continue-editing = 继续编辑

configuration-gui-daemon-preview = 守护进程预览

configuration-gui-discard-local-edit = 放弃本地编辑

configuration-gui-draft-changed-request-a-new-preview = 草稿已更改，请重新请求预览。

configuration-gui-draft-defaults = 全局传输默认值 r{ $revision }

configuration-gui-draft-profile = 传输配置文件“{ $name }” · { $identity }

configuration-gui-edit-profile = 编辑配置

configuration-gui-edit-transfer-profile = 编辑传输配置

configuration-gui-effective-job-options = 任务的实际生效选项

configuration-gui-finish-the-current-form-or-go-back-before-opening-another = 请完成当前表单或先返回，再打开其他配置。表单值已保留。

configuration-gui-global-transfer-defaults = 全局默认传输设置

configuration-gui-invalid-options = 请填整数。数据流数为 1 至 64，速率单位为字节/秒，最高 1 TiB/s。留空或填 0 表示取消自身限速，选择“继承”则沿用上级设置。

configuration-gui-job-changed-draft-kept-refresh-this-uuid-revision-before-applying = 任务已更改，草稿已保留。请刷新此 UUID 的修订版本后再应用。

configuration-gui-job-identity = { $name } · { $id } r{ $revision }

configuration-gui-keep = 保留

configuration-gui-keep-preserves-value-and-origin-reset-takes-the-current-chain = “保留”维持原值及其来源，“重置”按当前设置链继承，“自定义”会创建例外。请先检查守护进程返回的预览，再应用。

configuration-gui-new = 新建

configuration-gui-new-profile = 新建配置

configuration-gui-no-own-cap = 未设单独上限

configuration-gui-options-applied-with-revision-and-provenance-execution-was-not-restart = 已应用选项并记录其修订版本和来源。任务未重新启动。

configuration-gui-preview-effective-options = 预览实际生效的选项

configuration-gui-preview-mismatch = 预览与所选 UUID 和修订版本不符。请保留字段内容并重新请求预览。

configuration-gui-preview-policy = { $mode } · 最多 { $streams } 个数据流 · { $rate }

configuration-gui-profile-identity = { $id } r{ $revision }

configuration-gui-profile-is-no-longer-available-fields-are-kept-no-change = 配置文件已不可用，字段已保留，未应用更改。

configuration-gui-profile-mode = { $mode } · 最多 { $streams } 个数据流

configuration-gui-profile-summary = { $name } r{ $revision } · { $origins }

configuration-gui-profiles = 配置

configuration-gui-proposed-destination = 建议的目标：{ $destination } · { $origin }

configuration-gui-reading-this-uuid-revision-edited-fields-are-kept = 正在读取此 UUID 的修订版本，已修改的字段会保留。

configuration-gui-refresh-revision-and-base-keep-fields = 刷新修订版本与基准值，保留字段

configuration-gui-remove-confirmation = 移除配置文件“{ $name }” r{ $revision }。只要还有队列使用它，操作就会被拒绝。文件和任务将保留。

configuration-gui-remove-profile-2 = 移除配置…

configuration-gui-reply-mismatch = 响应与此次配置操作不符。请保留草稿，查看修订版本后再重试。

configuration-gui-revision-and-base-refreshed-name-keep-inherit-customize-choices-and = 修订版本和基准已刷新。名称、“保留”“继承”“自定义”的选择及其值均已保留。保存或重新预览前请先检查。

configuration-gui-revision-inspected-keep-inherit-customize-and-values-are-kept-request = 已查看修订版本。“保留”“继承”“自定义”的选择及字段值已保留，请重新预览后再应用。

configuration-gui-save-configuration = 保存配置

configuration-gui-the-read-ended-without-a-confirmed-reply-refresh-this-uuid = 读取已结束，未获得确认响应。请再次刷新此 UUID，字段已保留，未应用任何更改。

configuration-gui-the-read-was-superseded-by-a-newer-change-fields-are = 读取后又发生了更改。字段内容已保留，请再次刷新此 UUID 后再应用。

configuration-gui-these-are-recipes-within-the-daemon-profile-they-do-not = 这些方案仅存在于守护进程的配置文件中，不会创建进程或账号。更改方案或全局默认值不会追溯更改已接纳的任务和批次。

configuration-gui-this-uuid-was-retired-draft-kept-no-executable-job-can = 此 UUID 已移除。草稿已保留，目前没有可应用这些选项的任务。

configuration-gui-transfer-profile-name = 传输配置名称

configuration-gui-transfer-profiles = 传输配置

configuration-gui-use-a-1-128-byte-name-without-controls-and-valid = 请使用 1 至 128 字节且不含控制字符的名称，并填写有效的字段值。

configuration-gui-waiting-for-confirmation-the-form-is-kept = 正在等待确认，表单已保留。

configuration-tui-n-new-e-edit-v-sources-x = n 新建　e 编辑　v 来源　x 移除
    Esc 设置　q 退出

configuration-tui-tab-save-refresh-discard-enter-choose-esc = Tab 保存/刷新/放弃　Enter 选择
    Esc 保留并返回设置

configuration-tui-x-confirm-removal-esc-keep = x 确认移除 · Esc 保留

configuration-tui-up-down-scroll-esc-back = ↑/↓ 滚动 · Esc 返回

configuration-tui-n-new-e-edit-v-sources-x-2 = n 新建　e 编辑　v 来源　x 移除
    d 全局默认值　Esc 队列　q 退出

configuration-tui-tab-fields-save-revision-enter-apply-inherit = Tab 字段/保存/修订版本　Enter 应用
    inherit 继承，0 不限　Esc 返回

configuration-tui-x-confirm-removal-esc-back = x 确认移除 · Esc 返回

configuration-tui-transfer-profiles = 传输配置

configuration-tui-transfer-defaults = 全局默认传输设置

configuration-tui-transfer-profile = 传输配置

configuration-tui-save = [ 保存 ]

configuration-tui-refresh-revision-keep-fields = [ 刷新修订版本并保留字段 ]

configuration-tui-discard-edits-reload-observed = [ 放弃编辑并重新加载观测值 ]

configuration-tui-discard-edit-return-to-list = [ 放弃编辑并返回列表 ]

configuration-tui-a-apply-preview-esc-edit-up-down = a 应用预览　Esc 编辑
    ↑/↓ 滚动

configuration-tui-tab-fields-preview-revision-enter-choose-keep = Tab 字段/预览/修订版本　Enter 选择
    keep 保留已应用值，inherit 继承方案　Esc 返回

configuration-tui-apply-selected-fields-only = 仅应用选定字段：

configuration-tui-input-invalid = 输入过长或含有控制字符。请保留草稿并更正字段。

configuration-tui-fields-invalid = 请为策略使用 inherit，或指定模式、1 至 64 个数据流和非负速率。目录使用 inherit、none 或完整路径。请更正字段。

configuration-tui-defaults-cannot-inherit = 全局传输默认值无法继承。请明确选择模式、数据流数、速率和目录。

configuration-tui-profile-invalid = 请使用 1 至 128 字节的名称并填写有效的字段值，草稿已保留。

configuration-tui-preview-identity = 预览标识与请求不符，请刷新并重新预览。

configuration-tui-refresh-timeout = 刷新记录超时。请保留修改并再次刷新此 UUID。

configuration-tui-retired = 记录已移除。请保留修改并在文件库查看回执。当前无法应用。

configuration-tui-refresh-identity = 刷新记录所得的 UUID 或修订版本与先前读取的不符。请保留修改并再次刷新。

configuration-tui-acceptance-unproven = 已查看当前状态，原请求是否被接纳仍无法确认。请重新预览后再应用。

configuration-tui-patch-invalid = 字段可填 keep、inherit 或具体值。目录可填 keep、inherit:文件名 或完整路径。请更正字段。

configuration-tui-inspection-technical = 无法读取记录。请保留草稿并刷新此 UUID。技术详情（可能已缩短）：{ $detail }

configuration-tui-caps-stay = 0 表示不限单项任务，全局、主机和队列限制仍然有效。

configuration-tui-job-options-scope = 目录：第 0 代，尚无产物。上限继续有效。

configuration-tui-default-mode = 模式

configuration-tui-default-streams = 并发流

configuration-tui-default-rate = 任务速率（0 表示无单独上限）

configuration-tui-default-directory = 目录：none 或路径

configuration-tui-profile-name = 名称

configuration-tui-profile-mode = 模式：inherit/auto/sequential/manual

configuration-tui-profile-streams = 并发流：inherit 或 1..64

configuration-tui-profile-rate = 速率：inherit 或 0 以上的值

configuration-tui-profile-directory = 目录：inherit、none 或路径

configuration-tui-patch-mode = 模式：keep、inherit 或具体值

configuration-tui-patch-streams = 并发流：keep、inherit 或 1..64

configuration-tui-patch-rate = 速率：keep、inherit 或 0 以上的值

configuration-tui-patch-directory = 目录：keep、inherit:名称 或路径

configuration-tui-editor-revision = { $target } r{ $revision }

configuration-tui-record-revision = { $id } r{ $revision }

configuration-tui-policy-summary = { $mode } / { $streams } / { $rate }

configuration-tui-inspected-directory = 目录：{ $directory }

configuration-tui-no-directory = 无

configuration-tui-profile-row = { $name } r{ $revision }

configuration-tui-remove-confirmation = { $name }
    { $id } r{ $revision }
    仅移除方案。请先为使用此方案的队列更换方案。

configuration-tui-preview-fields = [ 预览选定字段 ]

configuration-tui-preview-destination = 目标：{ $destination }

configuration-tui-waiting = 正在等待确认…

pc-term-status = { $phase } / r{ $revision } / 周期 { $epoch }

pc-term-cohort = 本批任务：{ $total }，待处理：{ $pending }，已暂停：{ $paused }

pc-term-settled = 已恢复：{ $continued }，已跳过：{ $skipped }

pc-term-intent = 请求：{ $action } { $id }

pc-term-refreshed = 状态已刷新。

pc-term-confirmed = 操作已确认。如需逐项恢复已跳过的任务，请先检查。

pc-term-indeterminate = 结果尚未确认。按 F5 查看对应回执，此请求不会重复发送。

pc-term-await-barrier = 正在暂停，等待写入和文件发布完成。

pc-term-await-receipt = 正在等待守护进程的回执。

pc-term-discarded = 已放弃跟踪。守护进程的操作未被重复执行或取消，请先检查状态再继续操作。

pc-term-refresh-first = 更改配置文件前，请查看待确认的操作结果并刷新。

pc-term-wait-barrier = 请等待写入屏障完成后再继续。

pc-term-wait-ack = 正在等待守护进程回执，相关操作尚未确认完成。

pc-term-title = Liquid | 配置控制

pc-term-unavailable = 状态不可用，请刷新。

pc-term-schedule-review = 计划需要检查，已阻止接纳新任务。依次按 Esc 和 F7 检查或禁用计划。手动控制可能仍允许接纳。

pc-term-stale = 当前显示上次观测值，请先刷新再操作。

pc-term-held = 已保存待启动的任务和单独暂停的任务均保持原状。

pc-term-may-skip = 继续时可能跳过需要干预的任务。

pc-term-pause = 暂停此配置的传输

pc-term-continue = 继续这组任务并恢复接收新任务

pc-term-refresh = 刷新并核对状态

pc-term-discard = 放弃尚未确认的操作

pc-term-footer = Tab/方向键 选择操作　Enter 应用　F5 刷新
    Esc 返回　PageUp/PageDown 查看信息

pc-term-help = 暂停此配置文件中的传输，并可恢复本批暂停任务中可恢复的任务。

pc-term-help-show = 查看接纳状态、待完成操作以及上次配置文件操作的结果。

pc-term-help-pause = 暂停活动中的传输，阻止新任务启动，已暂缓的任务保持原状。

pc-term-help-continue = 恢复接纳新任务，并仅恢复本批暂停任务中可恢复的任务。

pc-term-help-request-id = 此次请求的 UUID。如果响应丢失，请一并保留 --revision。

pc-term-help-revision = 已读取的配置文件控制修订版本。省略时将读取一次。

pc-term-unexpected = 配置文件控制响应异常，操作前请刷新。

pc-term-reconcile = 请运行 profile-control show 查看状态，并保留以下参数：

pc-term-unconfirmed = 配置操作尚未确认。

pc-term-keep-paused = 保持手动暂停

pc-term-keep-paused-scope = 此次暂停将转为手动控制。下一个计划时间段开始时，传输仍将保持暂停。

browser-settings-title = 浏览器集成

browser-settings-description = 宿主安装及关联的配置

browser-gui-keyboard = Tab 切换操作 · F5 刷新 · Esc 返回设置

browser-tui-help = F5 刷新 · 上下键滚动 · Esc 返回

browser-cli-help-status = 检查本地宿主安装，无需启动守护进程。

browser-status-loading = 正在检查安装…

browser-status-idle = 选择“刷新”以检查本地安装。

browser-status-refresh = 刷新

browser-phase-unsupported = 此平台无法诊断浏览器宿主。

browser-phase-absent = 当前用户尚未安装 Liquid 浏览器宿主。

browser-phase-partial = 宿主安装不完整。

browser-phase-installed = 宿主的安装文件已通过验证。

browser-phase-conflict = 宿主安装中存在冲突的文件。

browser-phase-removing = 宿主尚未移除完毕。

browser-role-executable = 宿主可执行文件

browser-role-chromium = Chromium 清单

browser-role-firefox = Firefox 清单

browser-role-binding = 配置绑定

browser-state-missing = 缺失

browser-state-owned = 已验证

browser-state-foreign = 属于其他安装

browser-state-modified = 已修改

browser-artifact-line = { $role } · { $state }

browser-profile-matches = 宿主已关联到当前配置。

browser-profile-differs = 宿主关联到另一个配置。

browser-environment-matches = 宿主使用当前数据目录。

browser-environment-differs = 宿主使用另一个数据目录。

browser-next-absent = 使用 liquid-native-install plan 检查路径和权限。

browser-next-partial = 先运行 liquid-native-install doctor，再按安装 ID 执行修复。

browser-next-installed = 在关联的浏览器中打开扩展以测试连接。

browser-next-conflict = 运行 liquid-native-install doctor 以找出冲突的文件。

browser-next-removing = 运行 liquid-native-install doctor，然后使用原安装 ID 完成移除。

browser-error-busy = 操作正在进行中。请在结束后刷新。

browser-error-profile = 请选择有效的 Liquid 配置。

browser-error-installation = 无法验证安装记录。请运行 liquid-native-install doctor 进行检查。

browser-error-permission = 访问安装文件时被拒绝。请检查用户权限。

browser-error-unavailable = 目前无法运行本地诊断。请再试一次刷新。

browser-status-last = 上次检查成功的时间

browser-settings-local-group = 本地设置

browser-setup-plan = 检查安装计划

browser-setup-apply = 确认安装

browser-setup-review-removal = 检查移除计划

browser-setup-remove = 确认移除

browser-setup-intake = 浏览器链接的目标目录

browser-setup-cancel = 放弃更改

browser-setup-unsupported = 从 Liquid 注册宿主需要适用于此平台的安装程序。

browser-setup-invalid-profile = 请先选择有效的配置，再准备注册。

browser-setup-invalid-directory = 请选择已有目录的绝对路径。

browser-setup-host-missing = 请将 liquid-native-host 安装到 Liquid 可执行文件所在目录，然后重新检查安装计划。

browser-setup-busy = 正在执行注册操作。请等待完成后刷新状态。

browser-setup-changed = 请检查配置、文件和宿主诊断结果。确认前请重新查看预览。

browser-setup-unavailable = 目前无法为此用户注册。请检查权限并刷新状态。

browser-setup-receive = 配置 { $profile } 将在 { $path } 中接收链接。

browser-setup-targets = Liquid 将为此用户注册的文件

browser-setup-path = { $path }

browser-setup-review-apply = 确认后将在所列路径注册宿主及其两份清单。

browser-setup-plan-id = 计划摘要：{ $id }

browser-setup-review-remove = 确认后将移除安装 { $id } 管理的四个文件。任务和下载的文件均会保留。

browser-setup-installed = 宿主已注册。请在浏览器中打开扩展以检查连接。

browser-setup-removed = 已移除此用户的宿主注册。
