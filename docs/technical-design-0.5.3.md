# Datapier 0.5.3 技术方案

## 1. 目标与范围

0.5.3 改善 Tern 工作台的网格复制、长目录选择、结果说明浮层和插件文案，并精简高级值编辑与图片预览的发布依赖。方案以 Datapier 0.5.2 的实现为基线。 [上一版技术方案](technical-design-0.5.2.md)

| 能力 | 用户可见结果 | 宿主条件 |
|---|---|---|
| 网格复制菜单 | 数据网格只提供能按行或选区复制的 Datapier 命令，避免把截断的展示文本当成完整数据 | Tern 0.9.38 起支持隐藏原生 Copy |
| 大目录路径选择 | 滚动加载更多文件和目录，保留搜索、键盘导航及跨目录多选 | Tern 0.9.42 引入 Picker `window` 和 `range`，以 TSP 能力协商为准 |
| 结果说明浮层 | 点击浮层外部收起。浮层内部仍可阅读、选择文字及滚动 | Tern 0.9.35 引入 `actions.outside`，0.9.38 修复 modal 遮罩事件，本版从 0.9.38 启用新路径 |
| Tern 插件本地化 | 命令面板、Files 入口、待办 Widget 和插件提示使用中英文文案 | Tern 0.9.40 引入插件翻译目录和 `tern.i18n` |
| 高级值预览与依赖精简 | 图片由 Tern 原生组件显示，XML 值按普通文本编辑，JSON 保留专用校验和格式化 | 复用 TSP `image` |
| 日期与时间库迁移 | 使用 `time` 替换 `chrono`，保留 MySQL 日期、时长、时间戳和本地时间展示语义 | 复用 SQLx 的 `time` feature |

回归覆盖 Tern 0.9.45 的新版 Files 面板，以及桌面启动 Tern 时已有的受管 MCP 自动登记和固定命令安装。两项沿用 0.5.2 的使用方式。 [Files 导航设计](technical-design-0.5.1.md#3-实现设计) · [MCP 固定入口](technical-design-0.5.2.md#4-mcp-固定入口与使用说明)

正式安装、程序校验、更新和回滚沿用现有插件 ZIP 和六目标原生归档。 [现有安装与更新](../RELEASING.md#插件更新)

## 2. 宿主兼容与模块边界

普通终端 TUI、共享 Engine、IPC v6、配置 schema 6 和 MCP 工具契约沿用 0.5.2。Tern 工作台最低基线维持 0.9.29，Rust SDK 固定为 `tern-sdk 0.2.0`。Rust UI 从 SDK 的 `Session::caps()` 读取宿主名称、版本和能力。隐藏原生 Copy 与 `outside` 按宿主版本启用，版本未知时走原交互。Picker 优先判断宿主通告的 `window` 功能。SDK 缺少类型化字段时，使用其通用节点属性及原始事件接口表达公开 TSP 字段。 [TSP 握手](https://docs.stencil.so/tern/protocol/handshake.md) · [Rust SDK 会话](https://docs.rs/tern-sdk/0.2.0/tern_sdk/struct.Session.html) · [Rust SDK 握手字段](https://docs.rs/tern-sdk/0.2.0/src/tern_sdk/session.rs.html)

| 代码位置 | 实施职责 |
|---|---|
| [`grid_view.rs`](../crates/datapier-tsp/src/views/grid_view.rs)、[`menus.rs`](../crates/datapier-tsp/src/menus.rs) | 网格上下文菜单、结果说明和现有复制分派 |
| [`path_picker.rs`](../crates/datapier-tsp/src/path_picker.rs)、[`backend.rs`](../crates/datapier-tsp/src/backend.rs)、[`runtime.rs`](../crates/datapier-tsp/src/runtime.rs) | 本机目录读取、选择器快照、窗口切片和事件派发 |
| [`views.rs`](../crates/datapier-tsp/src/views.rs)、[`workbench/actions.rs`](../crates/datapier-tsp/src/workbench/actions.rs) | 结果说明的旧宿主交互、关闭动作及焦点状态 |
| [`window.luau`](../plugins/datapier/window.luau)、[`lib/locale.luau`](../plugins/datapier/lib/locale.luau)、[`lib/window_bridge.luau`](../plugins/datapier/lib/window_bridge.luau) | 插件文案、窗口注册及工作台语言同步 |
| [`value/media.rs`](../crates/datapier-core/src/value/media.rs)、[`editing/values.rs`](../crates/datapier-engine/src/server/editing/values.rs)、[`advanced/value.rs`](../crates/datapier-tsp/src/advanced/value.rs) | 图片内容类型识别、带预算的分块读取、宿主显示及高级值模式调整 |

## 3. 实现设计

### 3.1 数据网格复制

网格右键原生 Copy 读取点中节点的展示文字。Datapier 的「复制选中单元格」「复制选中行」及 MySQL「复制 INSERT」读取业务选区，并按需加载完整大值。对于具备应用复制入口的网格行和单元格，在相应的 `actions.menu` 加入 `{ id = "copy", hidden = true }`。列头、普通文本、编辑器及其他仍依赖原生 Copy 的节点保留宿主菜单。 [现有网格菜单](../crates/datapier-tsp/src/views/grid_view.rs) · [TSP 节点动作](https://docs.stencil.so/tern/elements/index.html)

继续依据右击目标和当前选区产生复制命令。保留单格、矩形选区、不连续选中行及已支持的 Redis 结果复制语义。TSV、NULL、二进制、隐藏列及生成列遵循现有复制规则。较旧宿主继续展示现有菜单，底部复制入口保持可用。 [当前复制规则](../README.md#常用操作)

### 3.2 大目录路径选择

常用路径字段复用现有原生 Picker，支持文件、多个文件、目录和保存位置。旧路径在每轮过滤后最多返回 256 项，并提示缩小筛选范围。支持 `window` 时，为每个目录和筛选组合在后台生成有界排序快照，沿用目录优先、名称排序、扩展名过滤和路径规则。后台按快照提供切片，使滚动可以访问超过 256 项的目录。 [现有路径选择语义](technical-design-0.5.1.md#36-文件与目录选择) · [Picker 协议](https://docs.stencil.so/tern/elements/lists.html#picker)

1. 先返回快照的真实总数和首个可用切片。`window = {at, size}` 表示切片起点与总数，`order` 只下发切片内的稳定条目 ID。宿主发出 `range {id, from, to}` 后，按零基半开区间补齐视口所需条目。切片变化沿用同一快照和条目身份，键盘移到窗口外时同步加载对应区间。
2. 快照只保存名称和类型等选择所需元数据。滚动复用已有排序结果，视图只下发当前所需条目并释放宿主侧无用的目录项缓存。目录枚举与快照受本机资源预算和 TSP `size` 上限约束。达到快照预算时提示缩小筛选范围。达到扫描上限时可输入完整名称定位，部分目录项不冒充完整目录总数。
3. 搜索、进入目录和关闭选择器使旧快照的选中和滚动事件失效。同一选择器在刷新时仍处理取消。回执匹配选择器实例、代次及目录身份后才生效。多选按绝对路径保存已标记文件，切片变化时保持选择。确认时移除已失效的路径，用户可重新确认剩余选项。文件打开、保存、导入和覆盖继续走各自入口的校验与确认。
4. 缺少 `window` 的宿主沿用最多 256 项的列表与搜索。目录无法读取、名称无法无损表示、目录变化或选择对象已失效时，沿用路径选择器的对应诊断，保留手输路径入口。

### 3.3 Archery 结果说明浮层

保持现有非模态结果说明，继续展示当前结果保存的来源、请求限制、脱敏和类型信息。使用 `actions.outside` 将触发按钮及其浮层作为同一个区域。点击区域外收起，原目标仍按自身动作处理。触发按钮、显式关闭和 Escape 走既有关闭逻辑，避免同一次点击同时触发收起和重开。 [当前结果说明](../crates/datapier-tsp/src/views/grid_view.rs) · [TSP 指针动作](https://docs.stencil.so/tern/protocol/input.html#pointer-actions)

关闭事件核对当前结果身份。切换标签、切换结果或打开独立模态流程时清理失效浮层。点击其他控件保持该控件的正常焦点行为，键盘关闭后返回原触发按钮。旧宿主沿用工作台根节点的关闭路径，新宿主使用浮层局部事件。

### 3.4 Tern 插件本地化

为 Luau 插件提供 `locales/en.json` 和 `locales/zh-CN.json`，统一命令面板、Files 按钮、待办 Widget 和插件提示的翻译键。Tern 0.9.40 或更新通过默认 `locales/` 目录和 `tern.i18n.t` 查找。暂用默认目录，保持现有 `plugin.toml` schema 字段；旧宿主由 Luau 读取同一套词条，缺失词条时回退英文。 [插件本地化清单](https://docs.stencil.so/tern/reference/manifest.html#localization) · [Tern 翻译 API](https://docs.stencil.so/tern/reference/api-shared.html#localization)

已绑定 Datapier 工作台时继续使用其有效语言，向 `tern.i18n.t` 显式传入 locale。关闭当前语言来源后，优先采用仍绑定的工作台语言。首次绑定前或没有剩余绑定时使用 Tern 界面语言，支持简体中文和英文，其他语言回退英文。有效语言变化时使用相同 ID 刷新窗口入口和 Carly 帮助。Rust 工作台继续维护自己的语言设置和词条。 [当前窗口语言同步](../plugins/datapier/lib/window_bridge.luau) · [窗口插件注册 API](https://docs.stencil.so/tern/reference/api-window.html)

### 3.5 高级值预览与依赖精简

图片仍由用户显式生成预览。Engine 识别 PNG、JPEG、GIF、WebP 和 UTF-8 SVG，沿用值会话、revision、分块读取和内存预算，将原始图片字节与 MIME 交给 TSP。预览须满足分块读取的内存预算，单张图片上限为 16 MiB，SVG 上限为 256 KiB。TSP 使用 Tern 原生 `image` 节点显示，位图尺寸和动画按宿主能力处理。宿主缓存显式预览的图片原始字节，用户仍可查看 Hex 或按原始字节导出。 [Tern 原生图片节点](https://docs.stencil.so/tern/elements/data.html#image)

移除高级值编辑器的 XML 模式、专用校验和格式化。XML 值使用普通文本编辑，既有 `.xml` 外部编辑文件继续按原记录识别和管理。保持 JSON 校验、格式化及单值导入导出的现有契约。

移除 `image`、`resvg`、`quick-xml`、`roxmltree` 的直接依赖及因此失去引用的传递依赖，在最终锁文件和发布目标依赖树中确认这四个库均已移除。发布沿用现有 Release 编译配置、压缩等级和组包脚本。独立 `datapier tui` 继续提供脱离 Tern 的配置和认证管理。 [Release 配置](../Cargo.toml#L73) · [组包方式](../RELEASING.md#构建与组包)

### 3.6 日期与时间库迁移

Core 和 TSP 统一使用 `time`，将 SQLx 的 `chrono` feature 切换为 `time`，迁移后核对发布目标的依赖树。MySQL `DATE` 使用 `time::Date`，`DATETIME` 和当前按会话时区读取的 `TIMESTAMP` 使用 `time::PrimitiveDateTime`，按现有格式输出日期和微秒。保留对协议 NULL、零日期和部分零日期的区分。MySQL `TIME` 继续使用 `MySqlTime` 表达负时长及超过 24 小时的值。 [SQLx MySQL 类型映射](https://docs.rs/sqlx/0.9.1/sqlx/mysql/types/index.html) · [现有日期解码](../crates/datapier-core/src/providers/mysql/results.rs)

新旧草稿、查询结果、导入导出和历史记录使用现有日期字符串与时间戳单位。TSP 按记录时刻取得系统时区偏移，保留历史和下次检查的本地时间展示格式。glibc Linux 定期重读系统时区，在工作台运行期间也可识别时区变化。 [系统时区偏移接口](https://docs.rs/time/0.3.55/time/struct.UtcOffset.html#method.local_offset_at)

## 4. 实施顺序与验收

1. 接入宿主版本和能力判定，完成网格菜单与结果说明浮层，并在当前 Tern 实窗验证。
2. 改造路径选择器的后台快照和切片事件，覆盖单选、多选、目录、保存位置及目录读取失败。
3. 整理和验证 Luau 翻译词条，复验 Files 入口、桌面启动 MCP 登记及已有安装方式。
4. 接通图片原始字节与 MIME 的分块预览，清理本地图片解码、SVG 渲染及 XML 专用模式，更新中英文提示与依赖锁文件。
5. 在独立迁移中替换 Core、SQLx 和 TSP 的时间库，核对日期值与历史展示的回归结果。

| 验收项 | 通过标准 |
|---|---|
| 网格复制 | 核对有业务复制入口的网格不会附加原生 Copy。复制单格、矩形选区、已选行、MySQL INSERT 及 Redis 值，核对 NULL、二进制和超过展示截断长度的大值。编辑器原生复制仍可用 |
| 路径选择 | 在支持 `window` 的实窗打开超过 256 个候选的目录，滚动并选中第 257 项以后和末项。用键盘进入未加载区间，验证跨目录多选、搜索、返回上级、关闭后重开、快速切换筛选及迟到回包。空目录、无权限和预算受限给出对应反馈 |
| 结果说明 | 用有结果说明的 Archery 查询及 Redis 命令分别验证按钮、显式关闭、Escape、点击浮层内外、点击相邻控件、结果切换和焦点恢复 |
| 插件本地化 | 核对首次绑定前的中英文宿主、其他宿主语言的英文回退、工作台语言与宿主语言不同、语言切换、插件重载和重复注册 |
| Files 与 MCP | 用 Tern 0.9.45 核对 Files 按钮、目录跟随、当前 tab 分屏、已有 pane 复用和项目列表定位。在 macOS 从桌面冷启动，核对受管 MCP 实际握手与固定入口安装，保留用户自定义配置 |
| 高级值编辑与图片预览 | 在 Tern 实窗中预览 PNG、JPEG、GIF、WebP、SVG，核对动画、宿主不支持的内容、超限及切换值后的迟到回包。验证 XML 文本可编辑、原字节可导出、遗留 `.xml` 文件可管理，并回归 JSON 校验和格式化 |
| 依赖精简与发布体积 | 检查发布目标依赖树和锁文件中四个库均已移除。用现有 Release 编译参数和同一组包脚本对照裁剪前后的归档字节数，并验证独立 TUI 可在无 Tern 的环境维护配置 |
| 日期与时间库迁移 | 核对发布目标依赖树；用 MySQL 日期、日期时间、时间戳、负值与跨日 `TIME`、微秒、NULL 和零日期验证查询及迁移。核对已有配置和历史数据可读，以及跨时区和夏令时边界的本地显示 |
| 安装与兼容 | 在 macOS arm64 使用正式形态的插件 ZIP 和匹配的原生程序归档验证干净安装。核对从 0.5.2 升级后的工作区和固定 MCP 路径，按现有流程复验回滚 |

本版运行验收范围为 macOS arm64 和当前 Tern 0.9.45。正式发布构建按[发布指南](../RELEASING.md#发布前检查)执行。

### macOS arm64 候选运行记录

- 在 Tern 0.9.45 实窗中，MySQL 网格右键只显示 Datapier 复制动作，复制单元格后在 SQL 编辑器中粘贴得到原值。矩形及整行复制保留 60,000 字节文本、NULL 和二进制，两种 INSERT 复制均保留完整字段并按选项处理自增主键。直连 Redis 的原值复制也通过。
- 缩至 680 × 670 的 Tern 窗口并展开侧栏时，数据网格底栏为单排。页内行数、分页、复制和详情完整可见，实际操作覆盖修改每页行数、往返翻页以及打开单元格详情。
- 查询文件选择器在含 372 个 SQL 文件的目录中滚动到第 257 项以后，通过滚动和键盘两种方式选中末项并回填路径。导入表单的 Picker 验证了跨目录多选、返回上级、重新打开、快速切换筛选、空目录和无权限反馈，以及目录超出预算后通过筛选恢复。隔离安装的候选插件从新版 Files 面板打开当前标签页的分屏，重复点击复用已有 pane。
- 使用最终候选插件在未绑定工作台时核对中文、英文宿主及法语宿主的英文回退。英文宿主下绑定中文工作台后，Datapier 命令使用中文。解除绑定、切换宿主语言和重载插件后，命令按当前语言显示，命令面板中每个命令只登记一次。
- MySQL 8.4.13、Redis 8.0.6 和 Archery 1.14.0 使用 Kiri 隔离部署。Datapier 经真实 Archery 完成登录、实例发现、MySQL 查询和 Redis `GET`。结果说明在点击浮层内部时保持打开，支持点击相邻控件和 Escape 收起。Redis 收起后可继续在相邻输入框执行下一条命令。
- Tern 原生图片实窗显示 PNG、JPEG、GIF、WebP 和 SVG，超限 SVG 与不支持的格式分别给出对应提示。实窗验证了 XML 纯文本编辑、原字节导出及 JSON 校验和格式化。MySQL 实窗保留闰日、`DATETIME` 和 `TIMESTAMP` 微秒、负跨日 `TIME` 及 SQL NULL。真实 MySQL 回归覆盖 0 年、零日期和会话时区，MySQL 与 Redis 的迁移专项通过。
- 最终候选在同一 MySQL GIF 值的预览区域实测连续播放两帧。PNG 截图在最终候选包冷启动后的 Tern 实窗截取。
- 高级值编辑在宽窗和窄窗中均将“继续编辑”和“丢弃”放在右侧。“继续编辑”保留原输入。原值编辑和多行粘贴后按字节比对导出内容，保留 CRLF、LF、尾部空行、制表符、不换行空格和零宽字符，原值内的 NUL 及其他控制字符也保持原样。历史 XML 编辑文件通过存储回归。
- 用现有组包脚本生成 macOS arm64 归档。0.5.2 基线为 25,168,187 字节，0.5.3 候选为 23,376,718 字节，减少 1,791,469 字节（7.12%）。隔离环境完成 0.5.3 候选与 0.5.2 的往返切换。最终候选在干净目录安装并冷启动，自动登记的固定 MCP 入口返回 23 个工具。独立 TUI 经 PTY 打开连接管理及配置表单。
