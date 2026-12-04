# 同类工具已把战场移到配置之外

同类工具里最值得 Bob AI Helper 借鉴的功能，都不在"写配置"这一步，而在它的前后：写之前把用户从网站一键带进应用，写之后持续告诉用户余额、状态和"为什么又不行了"。按优先级，建议先做五件事：把工作区里已经开工的三项（环境变量冲突、失败原因翻译、模型上限表）补全；加一个带"复制诊断报告"的一键体检页；把余额和状态放进托盘并做低余额提醒；注册自有 URL scheme 让 Bob API 网站的令牌页能"在 AI Helper 中打开"；增加配置漂移守护，发现客户端升级把配置改回去时一键修复。对照代码看，本项目在"先做真实流式测试再保存"、系统钥匙串存密钥、单客户端"恢复为官方"、Cursor 免证书桥接这四点上已经强于包括 cc-switch 在内的多数同类；缺口集中在托盘只有"显示/隐藏/退出"三项、没有 deep link、没有系统通知、没有漂移检测、没有 MCP/状态栏类增值项。通用路由网关、官方订阅多账号池、会话管理器、完整技能市场这四类不建议跟进，它们要么与单一中转站的定位不符，要么带来条款和支持风险。需要先说明的局限：研究员没有抓到 linux.do、V2EX、掘金、B 站等中文社区的讨论，多家中转站的官方文档没有读到，许多版本号和发布日期未经核实，所以下面的优先级是基于 GitHub 资料和代码核对的判断，不是用户需求的实测排序。

## 五类同类工具里，只有 Bob AI Helper 是"登录了账号的中转站自有桌面端"

调研覆盖的工具可以分成五类，每一类赢在不同的地方。第一类是配置管理器，以 cc-switch 为代表：**截至 2026-11-28 GitHub 显示 157,787 星，最新版 v4.0.44（2026-11-27）**，自 10 月 8 日以来 50 天发了 40 个版本，管理的客户端已到 18 个，功能早已从"切换供应商"扩展为配置管理、本地网关、MCP/技能/提示词中心、会话阅读器、用量面板和 CLI 安装器的合体（[GitHub releases](https://github.com/farion1231/cc-switch/releases)；[v4.0.44 notes](https://github.com/farion1231/cc-switch/blob/main/docs/release-notes/v4.0.44-en.md)）。第二类是本地代理与路由器：Claude Code Router（38.4k 星，v3 已变成带 SQLite 管理界面的桌面应用，并把 WorkBuddy 列入支持的客户端）和 CLIProxyAPI（59.6k 星）及其三十多个 GUI 外壳（[claude-code-router](https://github.com/musistudio/claude-code-router)；[CLIProxyAPI](https://github.com/router-for-me/CLIProxyAPI)）。第三类是厂商的 npx 向导，智谱 `@z_ai/coding-helper` 和 MiniMax `mmx-cli agent setup` 都会检测并安装客户端、写配置、提供 `doctor` 或 `--dry-run`（[Z.ai docs](https://docs.z.ai/devpack/extension/coding-tool-helper.md)；[MiniMax docs](https://platform.minimax.io/docs/token-plan/agent-setup.md)）。第四类是用量监控，ccusage 回答"已经花了多少"，CodexBar 和 Claude Code Usage Monitor 回答"这个窗口还剩多少"，并且把答案放在菜单栏（[npm ccusage](https://npmjs.com/package/ccusage)；[CodexBar](https://github.com/steipete/CodexBar)）。第五类是会话隔离型启动器，CCS、cc-mirror、ccm 等不改全局配置，而是在启动时注入环境变量或给每个档案单独的配置目录（[CCS](https://github.com/kaitranntt/ccs)；[cc-mirror](https://github.com/numman-ali/cc-mirror)）。

中转站自己怎么做客户端接入，是这次调研最有启发的发现：**它们基本不做**。new-api 在令牌列表里放了一个"CC Switch"下拉项，点击后通过 `ccswitch://` 深链把端点、密钥和模型交给第三方的 cc-switch；cc-switch 的集成指南称 New API 和 Sub2API 的密钥列表都已内置"导入到 CC Switch"按钮（[New API docs](https://docs.newapi.ai/en/docs/apps/cc-switch)；[Deep link integration guide](https://github.com/farion1231/cc-switch/blob/main/docs/guides/deeplink-site-integration-guide-en.md)）。中转站之间竞争的是 cc-switch README 里的赞助位和预设位，硅基流动甚至专门写了一篇"在 CC Switch 中使用 SiliconCloud"的文档（[cc-switch README](https://github.com/farion1231/cc-switch)；[SiliconFlow docs](https://docs.siliconflow.cn/en/usercases/use-siliconcloud-in-ccswitch)）。研究员没有确认到任何一家中转站有带账号登录的自有桌面端；最接近的是从 cc-switch 分叉的 LoongPort（141 星）：用户输入中转站域名登录一次，应用为账号可用的每个档位自动建密钥并写入 CLI 配置，还加了模型掉包检测和费用对账（[LoongPort](https://github.com/SailingLoong/LoongPort)）。这个"没确认到"有明显的取样限制：PackyCode、88code、AnyRouter、AICodeMirror、yescode、Right Code 的官方文档都没有读到，关于它们的描述全是二手信息。

这意味着两件事。一是 Bob AI Helper 已有的账号登录、令牌与分组选择、余额、分组健康度，正是 cc-switch 这类通用工具做不到的东西，应当继续往这个方向加码，而不是去追 18 个客户端的覆盖面。二是 cc-switch 的用户真实地在意"保存前能不能真测一次"：它卡片上的"连通性检查"按 README 的说法只检查地址可达、不发模型请求，用户为测试按钮被取消专门开过 issue 和讨论帖（[README FAQ](https://github.com/farion1231/cc-switch/blob/main/README.md)；[#1147](https://github.com/farion1231/cc-switch/issues/1147)）。这里有一个未解决的疑点：真实请求的"Stream Check"在 3.12 恢复过，4.x 界面里是否还在，研究员没有确认。同样，cc-switch 以"配置内部存在数据库里、需要不同的接入方式"为由暂不支持 Cursor（[Issue #1855](https://github.com/farion1231/cc-switch/issues/1855)），而其他 Cursor 桥接工具要么装自签根证书并改系统代理，要么依赖公网隧道（[cursor-byok](https://github.com/Yimikami/cursor-byok)）；本项目的补丁加本地桥接两者都不需要，这一点值得直接写进面向用户的说明里。

## 对照代码：四项已经领先，三项正在做，缺口在托盘、深链、通知和漂移

下表中"已有/在做/缺失"只陈述在 `src-tauri/src` 与 `src` 里实际读到或检索到的内容；"缺失"表示在所列位置检索不到相关实现，"未核查"表示没有读到足以下结论的代码。

| 借鉴点 | 主要来源 | 本项目现状（代码核对） | 适合放在 |
|---|---|---|---|
| 保存前真实流式测试 | cc-switch 用户诉求 | **已有**。`api_test.rs` 及 `test_*_stream` 系列命令；结果含状态码与一个 `latency_ms`，未见首字延迟字段 | 首页（现状） |
| 只改自己管的字段、写前备份 | cc-switch 4.0、zcf v5、MiniMax | **已有**。`safe_fs.rs` 的原子写与 `backup_then_atomic_write`；字段保留是 CLAUDE.md 的明文约定 | 底层 |
| 恢复为官方（含预览） | cc-switch"官方供应商" | **已有**。`restore_client_to_official`、`preview_client_restore`、`preview_client_reset` 均已注册 | 首页 |
| 密钥进系统钥匙串 | 多数同类未做 | **已有**（依据 CLAUDE.md 与 `secret_storage.rs` 的存在；未逐行阅读） | 底层 |
| 环境变量冲突检测与一键停用 | cc-switch、cc-switch-cli `env check`、MiniMax、OpenRouter | **在做**。`env_conflicts.rs` 只覆盖 Claude Code 的 8 个 `ANTHROPIC_*` 变量，扫描 zsh/bash/fish 启动文件和当前环境，停用前备份；首页配置完 Claude 后以 toast 提示。未见 Codex 的 `OPENAI_*`、Windows 注册表级变量、已缓存的官方登录 | 首页提示 + 体检页 |
| 失败原因翻成人话 | Cherry Studio、厂商排障表 | **在做**。`testFailure.ts` 把 401/403、402、404、429、5xx 和网络错误各翻成一句话，经 `TerminalTestModal` 显示到首页卡片；只有文字，没有对应的操作按钮 | 首页 |
| 模型上下文/输出上限表 | CCometixLine `models.toml`、MiniMax Codex catalog、Chatbox | **在做**。`model_limits.rs` 被 Claude、Codex、WorkBuddy、DSH、Accio、Cursor 六处调用；Claude 写入 `CLAUDE_CODE_MAX_CONTEXT_TOKENS` 等，Codex 写 `model_context_window` | 底层 |
| 客户端检测、运行中判断、重启 | Codex Switcher、CCRelay | **已有**。`app_paths.rs` 记录来源（运行进程/npm 全局/PATH 等），首页卡片有运行状态与重启；未见客户端版本号与重复安装诊断 | 首页 |
| 安装客户端 | zcf、智谱、MiniMax、cc-switch Apps 页 | **部分已有**。终端白名单里有 `npm i -g @anthropic-ai/claude-code`、`npm i -g @openai/codex`；`installer_download.rs` 覆盖 Accio、WorkBuddy、Cursor（文件名为 `*-Setup.exe`，macOS 行为未核查）；首页对未安装的主推软件打开官网下载页 | 首页 |
| 账号余额、用量日志、分组健康度 | cc-switch 卡片余额；分组健康度同类未见 | **已有**。`AccountBalanceCard`、`UsageLogsPanel`（服务端用量）、`ChannelGroupMonitor`（成功率、延迟、自动选最健康分组）；余额卡在主界面而非托盘 | 账号页/高级面板 |
| 托盘余额、状态角标、快捷操作 | cc-switch、CodexBar、Quotio | **缺失**。托盘菜单只有显示窗口、隐藏窗口、退出三项 | 托盘 |
| 低余额/到期系统通知 | CodexBar、Quotio | **缺失**。Cargo 依赖里没有通知插件，前端未检索到低余额提醒 | 托盘/系统通知 |
| 网站→应用深链 | `ccswitch://`、`aqbot://` | **缺失**。`Info.plist`、`tauri.conf.json`、源码中均未检索到 URL scheme 或 deep link | 首页入口 |
| 一键体检 + 可复制的脱敏诊断 | 智谱 `doctor`、Qoder、Codex doctor | **部分已有**。有 `check_bob_api_network` 和飞书反馈（附系统、版本、网络状态）；没有分步体检页，也没有可复制的诊断文本 | 首页入口，内容在二级页 |
| 配置漂移守护 | 同类均未见 | **缺失**。未检索到对已写入字段的指纹比对或文件监听 | 首页卡片状态 |
| 公告/故障横幅 | CodexBar 状态页轮询 | **部分已有**。`AnnouncementModal` 的公告是写死在前端的数组，不是从服务端拉取 | 首页 |
| Claude Code 档位映射与能力补偿 | OpenRouter、LiteLLM、new-api 导入框 | **部分已有**。三个档位变量都写成同一个模型；未见 `CLAUDE_CODE_SUBAGENT_MODEL`、`ENABLE_TOOL_SEARCH`、`[1m]` 处理 | 高级面板 |
| Cursor 补丁的安全护栏 | cursor-byok | **已有**。打补丁前检查 Cursor 是否在运行、校验 workbench 校验和，存在 `has_pending_patch_restore` 等待恢复检查；未见"已验证版本清单" | 高级面板 |
| 桥接的请求日志、用量统计 | CCR v3、ProxyPal | **未核查**。只确认 Accio 桥有"回落到官方"的开关与端口绑定重试 | 高级面板 |
| MCP、技能、状态栏 | cc-switch、zcf、CCometixLine | **缺失**。`claude.rs`、`codex.rs`、`lib.rs` 中未检索到 | 高级面板 |
| 会话级启动、按项目覆盖 | CCS、cc-switch-cli `start`、ccm | **缺失**。未检索到 `CLAUDE_CONFIG_DIR`、`CODEX_HOME`、`settings.local.json` | 高级面板 |
| 多语言界面 | cc-switch 8 种、CodexBar 23 种 | **未生效的迹象**。设置页有"界面语言"选项，但没有检索到 i18n 库或该设置在别处被读取 | 设置 |
| 签到、邀请 | 同类助手未见 | **缺失**（前端与 `auth.rs` 未检索到） | 账号页 |

## 第一优先：五件事都复用现成的基础设施

**先把已开工的三项补全。** 环境变量覆盖配置是 MiniMax 和 OpenRouter 文档里排在最前的失败原因：MiniMax 把 `ANTHROPIC_AUTH_TOKEN`、`ANTHROPIC_BASE_URL`、`OPENAI_API_KEY`、`OPENAI_BASE_URL` 列为"工具仍然连到别的服务"的原因，OpenRouter 还点名了缓存在 macOS 钥匙串里的官方登录需要 `/logout` 清掉（[MiniMax docs](https://platform.minimax.io/docs/token-plan/agent-setup.md)；[OpenRouter guide](https://openrouter.ai/docs/cookbook/coding-agents/claude-code-integration.md)）。现有 `env_conflicts.rs` 只管 Claude Code，下一步是补 Codex 的两个 `OPENAI_*` 变量和"已有官方登录"这一类冲突。失败翻译方面，`testFailure.ts` 已经分好了类，差的是每一类配一个动作：余额不足给充值入口，模型在当前分组不可用时建议换分组（`ChannelGroupMonitor` 已有健康度数据可用），密钥无效给重新登录。CLIProxyAPI 评论最多的几个 issue 正是用户分不清"上游限流""没有可用凭据""工具自身故障"（[CLIProxyAPI issues](https://github.com/router-for-me/CLIProxyAPI/issues?q=is%3Aissue+sort%3Acomments-desc)），一句话加一个按钮是对这类问题最直接的回应。

**一键体检页加"复制诊断报告"。** 智谱把 `coding-helper doctor` 作为排障第一步，Qoder 的网络诊断面板带"复制诊断报告"按钮（[Z.ai docs](https://docs.z.ai/devpack/extension/coding-tool-helper.md)；[Qoder docs](https://docs.qoder.com/qoder/network-proxy)）。对本项目，体检项可以是：网关是否可达、系统或环境代理是否生效以及是否绕过 127.0.0.1（8969 和 8787 两个桥接都依赖这一点，cc-switch 的本地路由就有与系统代理冲突的报告，见 [#1305](https://github.com/farion1231/cc-switch/issues/1305)）、密钥是否有效且分组里有所选模型、各客户端配置文件是否处于预期状态、是否有冲突的环境变量、桥接端口是否可用。每行给一句结论，能安全修复的给"修复"按钮。脱敏后的诊断文本一键复制，用户粘贴到 QQ 或微信群即可，这把社群答疑从来回截图变成一次粘贴。研究员没有在任何同类助手里看到诊断包导出或内嵌客服，所以这是差异化而不是追赶；同时也没有一家同类工具公开说明日志如何脱敏，这部分规则需要自己定。

**托盘显示余额与状态，并做低余额提醒。** cc-switch 的托盘每个工具一行，写着"名称 · 模式 · 供应商 · 额度"，图标只在需要注意时出现圆点；CodexBar 在数据过期或出错时把图标调暗，并在上游有故障时叠加角标（[cc-switch README](https://github.com/farion1231/cc-switch)；[CodexBar](https://github.com/steipete/CodexBar)）。CLIProxyAPI 在 v6.10.0 移除用量统计后，要求恢复的 issue 分别有 42 条和 22 条评论，说明用户把"看得见用量"当作核心功能（[CLIProxyAPI issues](https://github.com/router-for-me/CLIProxyAPI/issues?q=is%3Aissue+sort%3Acomments-desc)）。本项目已有钱包接口和托盘，缺的只是把两者接起来：托盘加一行余额、每个已配置客户端一行状态与"重新应用/恢复官方/打开"快捷项，余额低于阈值时发一次系统通知并附充值入口。这需要引入通知能力，目前依赖里没有。

**注册自有 URL scheme，同时兼容 `ccswitch://`。** 让 Bob API 网站令牌页出现"在 AI Helper 中打开"，链接里只带令牌 ID 和分组，不带密钥，应用登录后自己取密钥，这比 `ccswitch://` 把 `apiKey` 放进 URL 更安全。cc-switch 的做法里有三条值得照搬的规范：导入前弹确认框显示端点和打码后的密钥；默认不自动切换；可疑内容（本机或内网地址、`NODE_OPTIONS` 之类环境变量）高亮（[Deep link integration guide](https://github.com/farion1231/cc-switch/blob/main/docs/guides/deeplink-site-integration-guide-en.md)）。"应用未运行时点击链接不丢失"也应当处理，但 cc-switch 在 4.0.10 修复此问题的说法来自第三方文章，未对照官方更新日志。反方向的动作成本更低：在网站上提供"导入到 CC Switch"链接并争取成为 cc-switch 的内置预设，服务已经住在 cc-switch 里的用户。

**配置漂移守护。** 用户提交的问题报告里反复出现 Claude Code 自己改写配置：自动升级后 `settings.json` 只剩一项、`env` 块里的模型和地址回退成旧值、`/model` 命令整文件重写（[2.1.87 报告](https://claudeissues.com/issue/40714-auto-update-to-2-1-87-wiped-user-level-settings-plugins-and-mcp-config)；[env 回退报告](https://claudeissues.com/issue/76749-settings-json-overwritten-with-valid-env-stale-in-memory-config-re-persisted-not)）。这些是用户报告，原因未经官方确认；VS Code 扩展覆盖 `~/.claude.json` 导致每次启动都重新走引导的报告（[anthropics/claude-code #29029](https://github.com/anthropics/claude-code/issues/29029)）与本项目写入的 `hasCompletedOnboarding` 直接相关。研究员没有找到任何工具宣称做了这件事，但搜索范围有限，不能证明别人没有。实现上，每次写入后记下受管字段的指纹，应用启动或定时比对，不一致时在首页卡片显示"升级后设置被改回了，点这里修复"，`reset.rs` 的快照和 `safe_fs.rs` 已经提供了大部分管道。

## 第二、三优先与不建议跟进的四类

第二优先的事项价值明确但工作量或概念负担更大。**客户端版本与安装来源**：cc-switch 的 Apps 页显示每个 CLI 的版本、安装位置和来源，诊断 PATH、Homebrew、npm、nvm 等之间的重复安装，并按检测到的来源升级（[cc-switch README](https://github.com/farion1231/cc-switch)）；本项目已经知道来源却没有显示版本，也没有提示"装了两份"。安装环节可以学 MiniMax：执行前先显示将要运行的官方安装命令，安装失败允许跳过并继续写配置；面向大陆用户，DuckCoding 提供镜像安装脚本的做法说明安装源可达性是实际问题（[MiniMax docs](https://platform.minimax.io/docs/token-plan/agent-setup.md)；[DuckCoding mirror](https://mirror.duckcoding.com/downloads.html)）。**批量模型测试表**：api-check 并发测试多个模型，逐个显示响应时间并生成可复制的测试报告（[api-check](https://github.com/october-coder/api-check)）；本项目的流式测试是现成的引擎，加上首字延迟一列就能回答"我的分组里哪个模型现在最快"。**"这个应用改了什么"页面**：zcf v5 的 `plan` 在写入前列出每个文件的 diff，MiniMax 有 `--dry-run`（[zcf](https://github.com/UfoMiao/zcf)）；本项目恢复时已有预览，写入前只有确认步骤，补一个面向普通用户的版本即可，例如"将修改 Claude Code 的 2 项设置，可随时撤销"，再加一个可浏览的备份历史。**Claude Code 档位与能力补偿**：LiteLLM 文档指出，`ANTHROPIC_BASE_URL` 不是官方域名时 Claude Code 会关闭工具搜索，除非设置 `ENABLE_TOOL_SEARCH=true`；OpenRouter 文档给出了子代理模型变量和 1M 上下文的 `[1m]` 后缀（[LiteLLM tutorial](https://docs.litellm.ai/docs/tutorials/claude_responses_api)；[OpenRouter guide](https://openrouter.ai/docs/cookbook/coding-agents/claude-code-integration.md)）。这些开关在 Bob API 网关上是否生效取决于网关本身，需要先实测。**桥接可观测性**：CCR v3 对每个请求记录实际命中的供应商、模型、延迟、token 和估算费用（[claude-code-router](https://github.com/musistudio/claude-code-router)）；Cursor 和 Accio 两个桥接如果加上持久化的请求记录、"由回落线路提供"的标记和流式看门狗（首字超时、空闲超时、保证发出结束事件），能覆盖 CLIProxyAPI 评论最多的"卡死无响应"类问题。Cursor 补丁再加一份"已验证版本清单"，遇到未知版本先警告，对应 cursor-byok 自述的"Cursor 一更新就可能失效"。

第三优先是可选项。会话级启动（不改全局配置，只为这一次终端注入环境变量）是 CCS、cc-switch-cli、cc-mirror 的主打功能，约一千星的 Claude Desktop 多窗口工具说明"官方订阅与第三方 API 并存"是真实需求（[cc-switch-cli](https://github.com/SaladDay/cc-switch-cli)；[多窗口工具](https://github.com/TonF1917/claude-desktop-multiple-windows-different-api)），但它是另一种运行模式，只对混用官方订阅的用户有意义。精选的 5 到 10 个 MCP 或一个显示余额的 Claude Code 状态栏，比完整市场更适合本项目的用户；安装第三方 MCP 等于执行第三方代码，精选清单能避开供应链审查的负担。模型真伪探测（api-check 的指纹比对、LoongPort 的掉包检测）对自家中转站是信任营销而非工具需求。多语言界面只在目标用户超出中文圈时才值得做，而设置页里已有的语言选项看起来尚未真正生效，这一点应先确认。

四类功能不建议跟进。通用格式转换网关与故障转移队列是 cc-switch 最大的痛点来源：DeepSeek、Kimi 的协议转换报错、502、与系统代理冲突、端口绑定失败集中在本地代理上（[#3281](https://github.com/farion1231/cc-switch/issues/3281)；[#9334](https://github.com/farion1231/cc-switch/issues/9334)），直接写配置并用真实请求验证的做法天然避开这一类问题。官方订阅多账号池是 CLIProxyAPI 系工具的主要用途，cc-switch 自己的 README 都提示"可能违反厂商服务条款"（[cc-switch README](https://github.com/farion1231/cc-switch/blob/main/README.md)）。会话阅读器、工作树编排属于 IDE 领域。WebDAV 多端同步对单一账号登录的应用没有意义，登录本身就是同步。还有一条来自 cc-switch 的反面教训：4.0 整体改版后，要求恢复 3.x 界面的 issue 至今未关闭，维护者承认难以回退（[#7932](https://github.com/farion1231/cc-switch/issues/7932)）；本项目工作区里首页相关文件正在大改，保留熟悉的入口比追求焕然一新更稳妥。

## 首页只放"状态"和"一个按钮"，其余进高级面板

首页面向非技术用户，判断标准是这个功能能否不引入新概念就说清楚。适合首页的有：卡片上一句人话的失败原因加一个动作按钮；"发现旧设置会影响 Claude Code，点此停用"这类冲突提示；"升级后设置被改回了，点此修复"的漂移提示；未安装时的"帮我安装"；余额与低余额提示；"一键体检"的入口；从网站深链进来后的确认框。这些文案都可以避开令牌、分组、网关、Bridge、补丁、连通性这些词，例如体检结果写"网络正常""账号可用""Cursor 需要重新连接"。托盘是首页的延伸，同样只放余额、状态和三四个快捷动作。

应当留在高级面板的有：批量模型测试表与延迟排序、Claude Code 档位映射和工具搜索开关、桥接请求日志与回落标记、Cursor 已验证版本清单、会话级启动与按项目覆盖、MCP 与状态栏、诊断报告的完整原文、写入前的文件级 diff。体检页本身建议做成两层：首页只显示总体结论和问题条数，点进去才是分项列表；诊断报告的"复制"按钮可以放在首页的社群入口旁边，因为用户求助时正需要它，而报告内容不必在首页展开。

## 这份调研没有看到的地方

证据面有四处明显的缺口，会影响结论的可靠程度。第一，**中文社区完全没有覆盖**：linux.do、V2EX、掘金、知乎、B 站以及 Reddit、HN 的讨论都没有抓到，搜索返回的多是 SEO 教程和厂商页面，所以"用户最在意什么"只能从 GitHub issue 标题和评论数推断，而 cc-switch 按反应数排序的 issue 列表只读了 40 页中的第 1 页，多数 issue 只看了标题。第二，**中转站一手资料缺失**：PackyCode、88code、AnyRouter、AICodeMirror、yescode、Right Code 的官方文档没有读到，sub2api 用户控制台的功能没有核实，火山方舟、百炼、DeepSeek、硅基流动"没有官方助手"的结论来自搜索而非阅读其文档；"分组健康度、低余额提醒、公告、签到、邀请在同类助手中未见"因此可能低估了某一家已经在做的事。第三，**版本与日期多数未核实**：CCS、zcf（除 3.7.3 标签外）、ccman、cc-mirror、ccNexus、CodexBar、CLIProxyAPI、VibeProxy 等的最新版本和发布日期在抓取的页面上不可见；cc-switch v4.0.0 的确切发布日期、4.0.1 到 4.0.31 的大部分更新说明没有读；Claude Code Router v3 是否保留旧版的场景路由只有二手说法；CodexBar 支持的供应商数量在两个来源间相差数倍。第四，**若干具体说法是二手或单一来源**：cc-switch Windows 版停用一键安装、`codex doctor --network-only` 的内容、Cursor 内置网络诊断、Relaylens 的真伪探测原理，以及 Cherry Studio 健康检查的细节，都未经一手资料确认。

代码核对同样有边界。本报告对 `secret_storage.rs`、`reset.rs`、两个桥接和 `BatchTerminalModal.tsx` 只做了检索和局部阅读，没有通读；"缺失"的判断基于关键词检索，同一功能若用了别的命名就会漏掉。桥接是否已有请求日志、多语言设置是否生效、macOS 上的应用内安装流程，都标为未核查，动手之前应先确认。

## Conclusion

这次调研改变的认识是：竞争对手不是"另一个写配置的工具"，而是 cc-switch 已经成为中转站生态的公共客户端这一事实。中转站把客户端接入外包给它，换来的是通用但浅的体验：不知道用户是谁，不知道余额，卡片上的检查不验证密钥和模型。Bob AI Helper 握有账号会话，凡是需要"知道用户是谁"的功能，包括余额进托盘、按分组健康度给出换线建议、失败后直达充值、不带密钥的深链、可粘贴给客服的诊断，都是通用工具结构上做不了的，也是投入产出比最高的方向。

同时，与 cc-switch 的关系可以是互补而非对抗：导出 `ccswitch://` 链接、争取预设位，让已经习惯它的用户也能用上 Bob API；自有应用则服务那些不想理解"供应商""端点"这些词的人。真正需要补的一课不在功能清单里，而在验证方式：这份优先级没有任何用户侧数据支撑，上线前最值得做的是用本项目已有的遥测和社群，统计一次"配置成功后一周内又失败"的原因分布，用它来决定漂移守护、环境变量冲突、体检页三者谁先谁后。
