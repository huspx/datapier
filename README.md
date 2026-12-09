# Datapier

面向开发者与 AI agent 的多数据库工作台。统一连接、资源浏览、查询和数据编辑体验，保留不同数据库的数据模型与操作语义。

当前本地版本 **0.5.2** 支持 Tern 原生 SQL 编辑、Files 的 MCP 项目列表和外部 Agent 固定命令。工作区包含 macOS 桌面启动 Tern 时的 MCP 自动登记和固定命令安装修复。正式发布状态与下载资源以 [GitHub Releases](https://github.com/huspx/datapier/releases) 为准。

> 0.5.2 的验收标准和运行范围见 [0.5.2 技术方案](docs/technical-design-0.5.2.md#5-实施顺序与验收)。历史 Archery 运行范围见 [0.1.1 运行记录](docs/technical-design-0.1.1.md#12-实现与验证记录)。

## 当前开发功能

围绕“连接 → 浏览／查询 → 编辑 → 提交 → 导入导出”完成日常数据库工作流：

- **连接与工作区**：认证、TLS、数据库选择、只读／读写模式，多 tab、最近连接、草稿与布局恢复；多个 UI 共享 Engine。应用语言支持跟随系统、简体中文和英文，偏好按数据目录全局持久化并同步多窗口。
- **原生工作台**：共享连接导航与收展状态，MySQL database 进入资源树并按需展开；Redis 自动探测逻辑 DB 数量，探测失败显示未知，可手动覆盖。全局设置按常规、更新、编辑与文件、Archery、MCP 分组，更新策略使用「保存全局设置」；切换保留草稿，关闭与退出检查未应用内容。颜色跟随 TSP 主题。
- **MySQL**：支持 5.7／8.0／8.4；连接行提供新建数据库与关闭连接，连接设置支持时区、连接超时和执行超时。浏览完整结构，设计表、字段、索引、外键、CHECK 与表选项，草拟视图和触发器。已有表复用原“结构”tab，主要属性在 grid 内直接编辑，复杂属性置于下方；先预览冻结 DDL，再通过独立连接执行并读回。DDL 沿用连接配置与实际会话 SQL 模式，不恢复旧对象创建上下文；保留版本限制和元数据不完整原因。可证明单一基表映射的视图分别开放插入、更新和删除，DML 仍发往视图并遵守 CHECK OPTION。
- **Redis**：单节点 DB 选择，SCAN 增量浏览与 pattern／type 过滤；key 列表和分段树通过“加载更多”累积已加载项，明确扫描完成、失败或预算受限，不使用 key 页码。String、Hash、List、Set、ZSet 的查看与编辑；内容及身份替换冻结共同 WATCH 基线，拒绝碰撞，保留 TTL／field 期限与 ZSet score，首错停止并报告已生效及未确认项。
- **批量查找替换**：MySQL 支持选中行、当前页和当前筛选范围，Redis 支持已选 key 的内容与 key／field／member 身份。文本和正则预览可逐项排除；提交只处理准备时冻结的目标，收集失败不能提交前缀。
- **高级值与文件**：Text／Hex／JSON／XML 编辑、校验与受控格式化，PNG／JPEG／GIF／WebP 首帧和 SVG 静态预览；单值按真实字节导入导出。GUI／终端外部编辑器使用 argv 启动，显式读取修改后回填草稿，数据库提交仍须另行确认。遗留编辑文件可在设置中发现、导出和清理。
- **查询与命令**：执行全文或当前 SQL，支持 SQL 高亮、行号和逐语句执行，以及当前语句的普通 `EXPLAIN FORMAT=JSON`。原生编辑支持宿主的点击定位、拖选、复制、剪切、粘贴和撤销。MySQL 关键词、函数和目录补全显示为建议。首次执行前隐藏结果区，保留执行状态、取消、结果、错误、历史和查询文件。
- **数据 grid**：MySQL 列宽按当前页内容与可用空间自适应，自动列宽上限 480px，原位编辑期间保持列宽；支持手动列宽、隐藏／冻结列、单格与 Shift 矩形选择、行号单选和 Shift 连选，以及按 UI 系统使用 Command／Ctrl 增选。支持单元格／矩形选区和选中行复制、MySQL 基表 INSERT 复制、原位文本编辑和长值／JSON／NULL 编辑，直接预览真实变更 SQL／Redis 命令、有序参数、撤销、丢弃及冲突反馈。
- **数据交换与迁移**：多文件 CSV／类型化 JSON 导入导出，映射、转换与准备预览；MySQL 多表直接迁移支持库表列映射、条件及结构比较，Redis 迁移支持五种基础类型、前缀映射与绝对到期时间。任务按批流式处理，报告完成、失败和未发送等状态；不承诺跨 key 回滚或重启后自动续传。
- **SQL 备份与恢复**：MySQL 逻辑导出／恢复支持表、数据、视图、触发器、存储过程、函数和事件，恢复前预览并确认；SQL 文件兼容范围及权限取决于对象与目标数据库，DDL 不承诺整批回滚。
- **项目**：Git 可管理的项目目录保存逻辑连接、查询、布局与迁移预设；环境连接在本机绑定。项目可显式保存或导出归档，外部修改发生冲突时不会静默覆盖；凭据与本机绑定不进入归档。
- **MCP 项目**：按项目、环境、实例和实际 DB 管理关联与用途，客户端按自己的仓库上下文获取数据库推荐。清单与编辑表单分开，新建、编辑及项目设置使用独立对话框；仓库目录在项目设置中维护，不写入声明文件，也不改变既有授权。
- **Archery 来源**：登录服务，批量选择 MySQL／Redis 实例与 DB；实例和数据库分组展示，配置与变更预览分步完成，表单适配窄屏。MySQL 浏览结构和只读查询，Redis 执行受控只读命令，查看平台查询历史及检查 MySQL 上线 SQL。结果可查看、复制并导出本次缓存的 CSV／JSON；平台限制和脱敏影响随结果说明。Archery 不支持数据库编辑、导入和工单执行，Redis 返回平台文本，SCAN 不代表全库结果。
- **Archery 结果交互**：请求上限可选 100／500／1000，执行时来源和限制通过结果说明浮层查看；缓存结果支持每页 20／50／100 行及准确页码，翻页不重执行。关闭末标签仍保留当前连接和 DB。
- **MCP 与普通终端**：`datapier tui` 管理数据源、认证和设置；`datapier mcp` 保持 23 个 stdio tools。Tern plugin 准备并校验程序后自动登记受管 MCP 配置，保留用户自定义项；工作台与 MCP 使用同一解析后的数据目录。访问仍受可见范围、连接模式和权限约束，审批不能扩大权限。窗口提醒和待办用于处理审批与认证；系统通知及点击定位尚未验收。
- **实时分页**：MySQL 表和安全只读 SQL 默认每页 100 行，翻页重新读取；总数需显式统计。不能安全重放的语句只执行一次并分批读取，历史不保存结果行。

升级前退出所有旧客户端和 Engine，并手工备份一致的数据目录。0.5.0 使用配置 schema 6 和 IPC v6，不能与旧进程混用；从 0.4 首次升级须手工备份和安装，不支持原位自动升级。回退前导出需要保留的文件并恢复升级前备份；详见[升级说明](docs/technical-design-0.5.0.md#9-风险待验证项与交付状态)。

Archery SQL 检查取决于平台权限和配置；例如 v1.8.4 需管理员将账号 ID 加入 `api_user_whitelist` 并授予 SQL 提交权限。基础 Web 查询不要求这两项，详见[技术方案](docs/technical-design-0.1.1.md#65-mysql-上线-sql-检查)。

直连 MySQL 和 Redis 按单节点设计。任意 SQL 结果及无法证明映射的视图仍只读；直连读写连接可显式执行写 SQL。Redis Cluster／Sentinel、分区管理、在线 schema 迁移编排、鼠标拖拽列宽、鼠标框选和连续虚拟滚动不在当前范围内。显式生成的媒体预览会交给 Tern blob 缓存；数据库原值与查询结果仍只保留在 Engine 有界内存。

TLS 启用后校验证书链和主机身份。部分旧 MySQL 5.7／OpenSSL 构建虽列出 ECDHE 套件，实际无法协商；此时需修正服务端配置或使用具有可用套件的构建，客户端不会降低身份校验。当前 Oracle 与 Percona fixture 的具体范围见 [0.4.0 运行记录](docs/technical-design-0.4.0.md#14-验收矩阵与运行证据)。

## 安装与运行

从 [最新正式 Release](https://github.com/huspx/datapier/releases/latest) 下载该版本的 `datapier-plugin-<版本>.zip`，解压后在解压目录执行 `tern plugin install ./datapier`，然后在 Tern 命令面板选择 `New Datapier block`。该 plugin 自动下载并校验对应版本的程序；尚未公开的候选版本按[贡献指南](CONTRIBUTING.md#开发环境)构建和运行。

plugin 默认检查正式版本并提示。自动下载和退出后自动安装默认关闭，macOS 支持自动切换。使用固定 MCP 入口时，通过 `datapier plugin-switch` 手工更新或回滚。开发安装由用户自行维护。从 0.4 首次升级应先退出旧客户端和 Engine，备份数据目录。 [插件更新](RELEASING.md#插件更新)

更新设置分别显示插件包和程序归档的实际下载进度，校验通过后显示已准备。待办 Widget 可直接进入待审批或待认证；项目文档支持只读并排预览和标题定位，文本变更可用原生 Diff 查看。

需要独立运行时，取得与系统和架构匹配的二进制归档后解包。以下以 0.5.2 的 Unix 归档为例。Windows 使用对应 zip 中的 `datapier.exe`。

```sh
tar -xzf /absolute/path/to/datapier-0.5.2-TARGET.tar.gz -C /absolute/path/to/install-directory
/absolute/path/to/install-directory/datapier tui
```

在 TUI 中配置连接和认证；需要 Tern 工作台时，可运行 `tern -e /absolute/path/to/install-directory/datapier tsp`。开发构建和 plugin 启动见[贡献指南](CONTRIBUTING.md#开发环境)。

### 外部 Agent 的 MCP 配置

已安装正式 Tern plugin 时，在命令面板选择 **安装 Datapier 命令行入口**。命令会复制当前用户的固定可执行路径。macOS／Linux 使用 `~/.local/bin/datapier`，Windows 使用 `%LOCALAPPDATA%\Datapier\bin\datapier.exe`。把展开后的绝对路径填入客户端的 `command`。固定入口使用创建时登记的数据目录，无需配置 `PATH`。独立安装也可以使用自行维护的固定绝对路径，若要共享工作台配置，在客户端 `env` 中设置同一个 `DATAPIER_DATA_DIR`。

将下例的路径和可选连接 UUID 替换为实际值。省略 `--allow-connection` 时使用已保存的可见范围，指定时只能进一步收窄范围。

```json
{
  "mcpServers": {
    "datapier": {
      "command": "/absolute/path/to/install-directory/datapier",
      "args": ["mcp", "--allow-connection", "00000000-0000-0000-0000-000000000001"]
    }
  }
}
```

连接 ID 可通过 MCP 的连接发现工具获取。数据库凭据通过 TUI／TSP 配置，MCP stdout 专用于协议通信。

- **直接运行 omp**。在会话执行 `/mcp add`，选择 User 作用域。默认 profile 使用 `~/.omp/agent/mcp.json`，命名 profile 使用 `~/.omp/profiles/<name>/agent/mcp.json`。手工编辑配置后执行 `/mcp reload`。用 `/mcp list` 核对条目来源和状态，再用 `/mcp test datapier` 验证连接与工具。 [omp MCP](https://omp.sh/docs/mcp)
- **由 Tern 托管 omp ACP**。Tern 在本机 Host 的 `agents.mcp` 设置登记 Datapier，可限制适用 Agent。注册自定义 Agent，例如 `omp-acp`，命令填 omp 的绝对路径，参数填 `acp`。在项目目录运行 `tern acp omp-acp` 开启新会话。Tern 登记与独立 stdio 握手已有运行证据，Datapier 经 ACP 转发给 omp 仍待端到端验证。 [Tern 受管配置](docs/technical-design-0.5.0.md#5-功能2tern-mcp-自动注册) · [omp ACP](https://omp.sh/docs/acp#mcp-and-editor-capabilities)

已有外部客户端直接引用 `${DATAPIER_CACHE_DIR}` 下的版本化程序时，先安装固定入口，再将 `command` 换成该入口的绝对路径。保持 `mcp` 参数和所需的连接范围，重载客户端后重新验证连接。

### 本机数据与自动写入

| 位置 | 默认路径与写入时机 |
|---|---|
| 主数据目录 | macOS `~/Library/Application Support/datapier/`，Linux `${XDG_DATA_HOME:-$HOME/.local/share}/datapier/`，Windows `%LOCALAPPDATA%\datapier\data\`。直接启动时可用 `--data-dir` 或 `DATAPIER_DATA_DIR` 覆盖，固定 MCP 入口使用登记的数据目录。Engine 启动后写入 SQLite、锁和运行信息，并自动保存工作区、草稿及执行记录。项目暂存、表编辑文件和传输索引按操作产生。 |
| 程序缓存 | macOS／Linux `${XDG_CACHE_HOME:-$HOME/.cache}/datapier/`，Windows `%LOCALAPPDATA%\Datapier\cache\`，可用 `DATAPIER_CACHE_DIR` 覆盖。Tern 插件在准备对应版本时写入校验后的程序，开发安装写入 `dev-*`。 |
| Tern 配置与插件状态 | `TERN_CONFIG_DIR` 可覆盖 Tern 配置根，macOS 默认 `~/Library/Application Support/Tern/`。插件在 `plugin-data/datapier/` 保存状态及受管 launcher，并登记 `settings.json` 中的受管 MCP 条目。受管更新还会写入暂存与备份，并替换 `plugins/datapier/`。 |
| 凭据、IPC 与固定命令 | 已保存的密码和 TOTP 使用系统凭据库。Unix IPC 使用 `/tmp/datapier-<uid>/` 下的 socket，Windows 使用 Named Pipe。显式安装固定命令时写入 launcher 和安装登记。 |

早期版本留在主数据目录的 `cache.sqlite3` 和 `values/` 可在 TUI 中预览和清理。查询文件、项目保存及导出写到操作中指定的路径。更新回收范围和回滚材料见[发布指南](RELEASING.md#插件更新)。

## 操作演示

![Datapier 原生工作台操作演示](docs/assets/datapier-demo.gif)

## 常用操作

- **打开工作台与文件**：`New Datapier block` 开新 tab。Files 的「Datapier MCP 项目」在本机当前 tab 定位已有工作台或分屏打开。查询、导入导出、项目和证书等表单可手输路径，也可用同行的「浏览…」选择。
- **迁移与恢复**：在 Tern 工作台选择数据交换或 SQL 备份恢复，依次下拉选择连接、实际数据库与对象，字段映射从真实列中选择；输入文件先发现字段或 SQL 对象，新建目标进入独立表单。先准备并检查预览，再确认执行，完成后查看任务报告。失败或取消后先核对实际生效范围，再选择可续作的条目，不自动重放未知结果。
- **项目共享**：创建项目后配置逻辑连接和查询，按环境绑定本机连接并显式保存；项目目录可交由 Git 管理，也可导出归档供其他工作区导入。外部文件变化触发冲突时先核对后再保存。
- **MCP 数据库关联**：进入“项目 → MCP 项目”，选择项目和环境，点击“关联数据库”，在对话框中选择已有实例及 MySQL 数据库或 Redis DB；不填写资源别名。保存后返回当前环境清单，编辑和取消使用独立表单；“项目文件”保留 Git 查询与连接映射。
- **右键菜单**：MySQL 直连连接行提供“新建数据库…”与“关闭连接”，并保留设置、复制名称和确认删除。新建数据库从服务器读取字符集及排序规则候选，随输入实时显示 DDL，仅需点击“执行”，取消直接关闭；连接关闭或只读时禁用建库。关闭连接先整体检查当前工作区所属标签的草稿与任务，等待相关会话关闭后移除全部所属 tab 并清空数据库树，保留配置和其他连接；再次点击连接行建立新连接及 tab。删除 MySQL 或 Redis 连接会先关闭其全部所属 tab 和已建立会话，再删除配置；失败保留配置，其他窗口占用时明确报错。数据库提供展开／折叠、刷新、复制名称和确认删除；表另有结构、DDL 和删除入口。库／表删除仅用于可写 MySQL，使用独立会话并保留停止等待入口。
- **连接表单**：每次新建使用独立的空白表单；测试与保存为文字按钮。设置名称统一为“时区”“连接超时”“执行超时”，按数据库能力展示；MySQL 时区默认留空，使用服务器默认，已保存的显式时区保持不变。Redis 默认 DB 可直接输入，数据库数量可自动探测或手动覆盖；探测失败时数量未知。两个超时字段按秒配置，留空继承全局值，收在默认折叠的“超时设置”中，位于“TLS 与证书”上方；校验失败自动展开并定位错误。SQL 传输和结果统一为 `utf8mb4`，不提供其他连接编码；数据库自身的字符集可在建库／表选项中设置。进入连接设置前先整体检查并关闭该连接在当前工作区的全部标签，等待会话关闭确认后打开表单；草稿或任务阻止整个关闭动作，其他连接标签保留。保存应用新配置，已有所属标签的重连重新加载权限及编辑基线；已关闭标签不自动重建。
- **行操作与复制**：右击单元格可通过应用菜单“复制选中单元格”复制单格或矩形选区，底部 copy 图标也可复制；grid 不绑定 Ctrl+C 或 Command+C。复制会在后台完整读取大值，保留 TSV、NULL 和二进制语义。宿主自动附加的原生 `Copy` 只复制右击节点展示文字，不能读取应用选区或完整大值。右击已选行保留精确行集；复制选中行和两种 INSERT 包含隐藏列，生成列始终省略，第二种 INSERT 额外排除自增主键。编辑器有焦点时复制编辑文本。删除 N 行经确认后形成草稿，显式提交才写库；单元格详情从底部入口打开。
- **Redis 多选**：key 普通单击单选，复合条目通过行号选择；Shift 连选，Command／Ctrl 增选，右击已选项保留选集。key 菜单打开右击目标，复制／删除作用于选集；复合类型菜单打开所属 key，复制／删除作用于选中条目。标题删除整个 key，内容工具栏删除选中条目，按钮沿用 quiet 背景，仅 trash 图标使用危险色。删除经确认形成草稿，显式提交才写库；导入、导出为独立入口。
- **Redis 完整值**：String 大值可通过“读取完整值”分块加载后按 Text／JSON／HEX 查看；只读复合类型可选中单元格，通过底部详情读取完整值，无需创建编辑草稿。
- **Redis CLI**：头部明确当前输入目标及定位结果的实例、DB 和耗时；逐次保留命令、执行时目标、状态、耗时与结果引用，切换 DB 或执行后续命令不覆盖旧记录。点击记录内容定位当前仍存活的结果并恢复分页；复制和导出仅使用仍保留的结果与大字段，过期或释放后只保留记录，不恢复数据或重放命令。直连 CLI 的 SELECT 成功后后续命令使用所选 DB，浏览连接仍使用原 DB；AUTH 在创建任务前拒绝。直连 CLI 支持拖拽调整比例；输入区 Tab 可进入高度控制，方向键每次调整 5 个百分点，Home／End 设置 15%／85% 偏好，受上下区域最小可用空间约束。比例在当前 UI 工作区会话内保留，收起重开及切换标签后恢复，窗口缩放按比例重算；Archery CLI 占满剩余工作区。
  直连批次可跨 DB：记录保留批次开始的 DB，每项结果与复制日志标记对应命令执行时的 DB；失败时显示最后确认的命令 DB，连接失效时当前输入目标显示未知。
- **退出**：点击侧栏底部退出入口或按 `Ctrl+Q`，保存工作区后返回 shell；待提交变更保留为草稿，保存失败时留在工作台。设置、快捷键帮助和退出在展开导航中显示左对齐的图标与文字，窄轨中图标居中。
- **连接失败**：错误条提供“重试连接”和“连接设置”。MySQL 5.7 等实例启用 `require_secure_transport` 后，3159 错误另提供“启用 TLS”：打开并勾选连接表单，按证书配置填写 CA，保存后重新打开连接。表单测试失败保留输入，CA／身份校验失败保留原始原因。
- **认证与写入**：Engine 冷启动后首次打开已有 Archery 连接时，工作台先尝试使用已保存的密码，登录成功后续接原连接请求一次。需要人工补充时显示密码或验证码步骤。已失败的 SQL／Redis 命令需手动重试。MySQL 启用 TLS 时校验证书链和主机身份。结构化写入使用严格模式并检查字符列长度，避免静默截断。CALL 未消费终态时若结果处理或解码失败，结果标为待确认并保留诊断。
- **SQL 编辑和执行计划**：首次点击可能只聚焦。聚焦后点击移动光标，拖选由宿主管理。Command／Ctrl＋Enter 执行最后同步光标所在语句，`F5` 执行全文。可用行号按钮直接执行指定语句。「查看执行计划」对最后同步光标所在语句发送普通 `EXPLAIN FORMAT=JSON`。Archery 检查使用全文。选区执行、选区格式化和写入补全暂不可用。
- **品牌入口**：应用侧栏显示自绘 Datapier SVG；Tern plugin 和命令面板使用内置 `database` 图标。
- **快捷键**：点击设置与退出之间的键盘图标打开帮助，键位随 UI 平台显示 Command／Ctrl。完整绑定和系统辅助键适配边界见[设计说明](docs/ui-redesign.md#快捷键与系统适配)。macOS 标签关闭按钮在名称左侧，Windows／Linux 在右侧；网格撤销支持 Command／Ctrl+Z。
- **批量关闭标签**：右击标签可关闭其左侧、右侧或全部标签；以右击目标的位置为准，整批检查草稿和任务。关闭全部后保留零标签空态，可新建查询或选择连接，重开工作区保持该状态。
- **任务详情与表单**：任务详情显示创建时冻结的连接和资源、真实开始时间与耗时、实际结果集及执行文本；历史缺失字段明确显示“未记录”。表单提交校验必填、条件必填与类型范围，错误保留输入并定位字段；SQL 空字符串、NULL、默认值和 Redis 空字节按各自语义处理。


## 目标平台

| 平台 | CPU 架构 | 原生构建目标 |
|---|---|---|
| macOS | x86-64、arm64 | Darwin |
| Linux | x86-64、arm64 | GNU／glibc |
| Windows | x86-64、arm64 | MSVC |

六种组合作为原生构建目标。CI 使用 macOS 26、Ubuntu 26.04、Windows Server 2025／Windows 11 Arm64（Visual Studio 2026）的 GitHub 免费标准 Runner。Runner 镜像是构建基线，产物的最低系统与 glibc 要求按候选归档及实际运行验证记录。Linux 构建依赖 `pkg-config`、`libdbus-1-dev`，系统凭据使用 Secret Service；TLS 使用 Rustls，SQLite 随程序构建。

Datapier 0.5.0 的完整 Tern 集成需要 **Tern 0.9.29 或更新**，Rust SDK 固定为 **0.2.0**；实际环境与覆盖范围见 [0.5.0 验收记录](docs/technical-design-0.5.0.md#8-验收矩阵与验证方式)。直连数据库支持 MySQL 5.7／8.0／8.4、Redis 6.2／7.2／8.0 单节点，数据库服务可以运行在独立服务器上。

## 架构设计

```mermaid
flowchart LR
    P["Tern 启动 plugin · Luau"] --> U["datapier tsp · Rust TSP UI"]
    T["datapier tui · 终端配置"] <--> E["共享 Engine"]
    M["datapier mcp · stdio"] <--> E
    U <-->|本地 IPC| E
    E --> C["Rust Core"]
    C --> MY["MySQL provider"]
    C --> RE["Redis provider"]
    C --> AR["Archery HTTP 只读来源"]
    C --> S["SQLite 与系统凭据库"]
```

六个 crate 分别承担 CLI 分派（`datapier`）、数据库语义（`datapier-core`）、共享进程与 IPC（`datapier-engine`）、Tern 工作台（`datapier-tsp`）、普通终端配置（`datapier-tui`）和 MCP 适配（`datapier-mcp`）。macOS／Linux 使用 Unix domain socket，Windows 使用 Named Pipe；Tern 原生渲染 TSP 界面。

主要技术栈为 Rust 1.100.0／edition 2024、Tokio、Serde、官方 `tern-sdk`、SQLx、redis-rs、SQLite、keyring 和 sqlparser-rs。数据库 provider 随 Engine 编译发布，PostgreSQL、MongoDB 属于后续扩展方向。 [开发环境](CONTRIBUTING.md#开发环境)

数据处理遵循类型保真、增量读取和显式提交：大整数与精确小数保持精度，二进制可逆传输，Redis 修改默认保留 TTL；写入结果无法确认时记录待确认状态，不自动重放。

任务状态由事件及时通知，结果按需读取并保留有界会话内存，查询结果与编辑原值基线不落盘；历史不保存结果行。安全只读源的完整导出显式重查并流式写入文件，不能安全重放的结果只导出仍保留范围，不自动重放写操作。

本地磁盘满导致最终任务记录无法保存时，Engine 在存活期间返回明确存储错误；可能已发送的写入进入待确认状态，需人工核对。该内存状态不保证跨 Engine 重启保留，重启后仍按已保存的发送阶段恢复。

结果生命周期受所属会话和内存限额约束；关闭会话或重启后不恢复历史结果。改用会话密码时先清除旧系统凭据，删除失败会保留连接配置并报告错误。

## 版本路线

| 版本 | 目标 |
|---|---|
| 0.1.0 | MySQL／Redis 基础数据库工作台 |
| 0.1.1 | Archery 只读访问与 MySQL 上线 SQL 检查，能力已纳入当前候选 |
| 0.2.0 | MCP stdio、普通终端配置、实时分页与结果不落盘，能力已纳入当前候选 |
| 0.3.0 | 结构设计、可更新视图、批量修改与高级值编辑，能力已纳入当前候选 |
| 0.4.0 | 数据交换、结构与数据迁移、SQL 备份恢复及 Git 项目 |
| 0.5.0 | SQL 上下文补全、Tern MCP 自动登记、本机项目／环境与 MCP 资源推荐、plugin 更新及 O1—O23 Tern 集成优化 |
| 0.5.1 | Tern Files 项目入口、查询路径隔离、原生路径选择与鼠标反馈 |
| 0.5.2 | SQL 原生编辑、Files 项目列表修复、外部 MCP 固定入口 |
| 0.5.3 | Tern 网格复制菜单、大目录路径选择、结果说明浮层与插件本地化（规划） |

后续版本尚未承诺发布日期；PostgreSQL／MongoDB 暂未绑定交付版本。

## 文档与开发

- [产品规划](docs/product-plan.md)：产品范围、架构、平台矩阵、版本路线与质量标准。
- [0.1.0 技术方案](docs/technical-design-0.1.0.md)：模块、IPC、数据模型、数据库实现、分发及验收要求。
- [0.1.1 技术方案](docs/technical-design-0.1.1.md)：Archery 来源、升级边界和当前验收记录。
- [0.2.0 技术方案](docs/technical-design-0.2.0.md)：MCP 工具、独立配置、权限与审批、实时查询、升级设计及验收状态。
- [0.3.0 技术方案](docs/technical-design-0.3.0.md)：结构设计、可更新视图、批量替换、高级值、外部编辑器及当前运行验收范围。
- [0.4.0 技术方案](docs/technical-design-0.4.0.md)：数据交换、迁移、SQL 备份恢复及项目的设计与契约；实际验收按当前候选证据报告。
- [0.5.0 技术方案](docs/technical-design-0.5.0.md)：四项核心功能、Tern 优化、升级契约及实际验收范围。
- [0.5.1 技术方案](docs/technical-design-0.5.1.md)：Tern Files 导航、查询 SQL 路径、Engine 启动、路径选择器与鼠标反馈的设计及验收要求。
- [0.5.2 技术方案](docs/technical-design-0.5.2.md)：SQL 原生编辑、Files 的 MCP 项目列表修复、跨平台 MCP 固定入口及 Tern／omp 配置。
- [0.5.3 技术方案](docs/technical-design-0.5.3.md)：Tern 交互改进的设计、兼容策略和验收要求。
- [UI 设计规范](docs/ui-guidelines.md)、[交互设计稿](docs/ui-redesign.html)及[设计说明](docs/ui-redesign.md)：通用视觉与组件约定、界面交互、文字约束和视觉对照要求。
- [贡献指南](CONTRIBUTING.md)：文档职责、开发环境、编码与模块边界、隔离验证及 PR 说明。
- [发布指南](RELEASING.md)：产品版本来源与派生、发布前检查、原生组包及人工发布核对。
- [变更记录](CHANGELOG.md)：按版本维护的变更内容；实际发布状态以 GitHub Release 为准。
- [Agent 工作入口](AGENTS.md)：必读文档、执行授权和交付约束。

本地开发与发布脚本使用 Python 3.15 标准库，格式化沿用 dprint 的 Ruff Wasm 插件；安装和运行 Datapier 无需 Python。构建、Tern 启动及 plugin 开发方式见[贡献指南](CONTRIBUTING.md#开发环境)，常规检查与真实数据库回归见[测试与验证](CONTRIBUTING.md#测试与验证)。PR 仅在 runner 内打包验证，合并到 main 后直接上传版本草稿 Release，全程不保留 Actions artifact；草稿须经维护者验收和发布，具体见[发布指南](RELEASING.md)。

验收标准及运行范围见 [0.5.2 技术方案](docs/technical-design-0.5.2.md#5-实施顺序与验收)。发布门禁见 [发布指南](RELEASING.md#发布前检查)。

## 许可证

项目采用 [MIT License](LICENSE)。
