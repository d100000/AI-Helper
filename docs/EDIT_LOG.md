# 编辑日志

这个项目由 Claude 和 Codex 一起修改。每次改完代码、配置、脚本或文档，在这里加一条；每次 push、打标签或发布 Release，在「上传日志」加一行。开工前先读最上面几条，了解另一方刚改了什么、留下了什么没做完。

怎么写、什么时候写，见 `.agents/skills/edit-log/SKILL.md`。这个仓库是公开的：不要写密钥、令牌、账号、邮箱、本机路径或客户信息。

## 在 Claude 和 Codex 之间接手

- **共用一个工作目录**时，另一款软件能立即读到已保存的文件。先运行 `git status -sb`，再看本页最新的编辑和上传记录，确认分支、未提交改动及待办。写日志前重新读取，保留另一方刚加的条目。
- **使用不同克隆或工作树**时，先确认对方工作的分支与 PR。另一台电脑只能取得已推送的提交。运行 `git fetch origin` 后，再用 `git status -sb` 核对当前分支与上游的差距；若工作区干净且只落后上游，可用 `git pull --ff-only` 同步。若分支已分叉，先比较两边的提交和日志，再合并双方的条目。
- **交给下一位时**，在编辑记录里写明改了什么、实际验证结果和遗留事项。上传表注明远端分支或 PR 链接，并区分已推送、已合并和已发布。两份提交哈希不同但内容相同时，可用 `git rev-parse '<提交>^{tree}'` 核对整棵文件树。

新克隆中，Codex 的入口是 [.agents/skills/edit-log/SKILL.md](../.agents/skills/edit-log/SKILL.md)，Claude Code 的入口是 [.claude/rules/edit-log.md](../.claude/rules/edit-log.md)。两者都指向本页。

## 编辑日志

新的在上。时间是写日志那台电脑的本地时间。

<!-- EDIT-LOG:新条目加在这一行下面 -->

### 2026-12-29 21:20 · Codex · Apple 芯片 Mac 第 3 版支持配置后直达 Claude App 和 Codex

- **分支** `feat/group-setup`
- **改动** 基于 `v1.0.97-macos.2` 提取桌面应用改动，单独配置 Claude 时同步命令行和桌面版，配置 GPT 后打开 Codex。核对通过后仅打开对应桌面应用，不启动终端，批量配置只显示结果。保留原有手动配置入口，区分本地手动配置和各登录账号的撤销记录。
- **文件** `src-tauri/src/mac_desktop/`、客户端配置、账号与恢复模块，首页卡片、桌面应用面板、分组选择与核对、两套前端测试和 `docs/releases/v1.0.97-macos.3.md`。
- **验证** 隔离快照通过类型检查、渲染层构建、181 项前端检查、20 项分组测试、618 项 Rust 库测试（另有 10 项默认忽略）、Rust 格式和严格 Clippy。离线 Chromium 和 macOS WKWebView 覆盖单项启动、切回、缺失应用、重试、撤销和批量配置。上一版更新模块在发布前确认无待升级版本。
- **范围** 仅针对 Apple 芯片 Mac。保留工作区中的登录、诊断及其他并行改动，未替换本机应用，未写入真实客户端配置。正式签名、公证和在线升级核对见上传日志。

### 2026-12-29 21:01 · Codex · Apple 芯片 Mac 单独配置后直接打开 Claude App 或 Codex

- **分支** `feat/group-setup`
- **改动** Claude 一次同步 CLI 和桌面版，在桌面配置库中单独维护 AI Helper 档案，通过凭据助手读取已核对的密钥。按应用标识识别 Claude、Codex 和集成 Codex 的 ChatGPT。单项配置连续两次核对通过后打开桌面应用，已运行时切回原窗口，必要时提示手动重启。批量配置只显示结果。未安装或打开失败时可下载或单独重试打开，不自动启动终端。
- **恢复** 重复配置跳过相同内容。首页更多菜单可单独撤销上一次配置，和恢复为官方分开。撤销核对账号、配置版本、文件及登录状态。恢复前检查 Claude 档案，保留用户自己的档案和选择。写入失败时回退已完成的改动，遇到后续外部修改会停止覆盖。
- **文件** `src-tauri/src/mac_desktop/`、应用路径、会话、Claude、Codex、登录凭据、恢复和命令注册，`src/lib/desktopApps.ts`、分组配置与复核、首页卡片、配置弹窗、应用面板、环境设置及前端测试。
- **验证** Apple 芯片目标通过 Rust 格式检查、严格 Clippy、调试构建和 630 项库测试，另有 10 项默认忽略。类型检查、渲染层构建、196 项前端检查、20 项分组测试通过。临时目录中用调试程序验证凭据助手的 7 种输入。离线 Chromium 与 macOS WKWebView 覆盖单项、切回、缺失应用、重试、撤销和批量配置，未调用终端。
- **范围** 只读确认本机 Claude 和 Codex 的安装及运行状态。界面测试使用模拟命令，未切换或重启真实客户端，未修改实际账号配置、调用付费模型、安装或发布。保留工作区已有的诊断等并行改动。

### 2026-12-29 19:25 · Codex · Apple 芯片 Mac 配置失败可定位原因，项目默认按完整流程打包发布

- **分支** `feat/group-setup`
- **改动** 分组和高级配置显示具体错误与处理步骤，可复制脱敏诊断，按原因打开访达、系统设置或钥匙串访问。区分安装位置、配置格式、读写权限和登录项异常，修复后可仅重试未通过的客户端。新增项目技能 `ai-helper-macos-release` 和只读验证脚本，打包请求默认新增 Apple 芯片 Mac 版本，推送到项目仓库并发布为 Latest。
- **文件** 配置弹窗、错误分类、分组配置和回读模块，Rust 的 Codex 登录项、配置和系统设置入口，前端测试，`.agents/skills/ai-helper-macos-release/` 和 `docs/releases/v1.0.97-macos.2.md`。
- **验证** 隔离快照通过 603 项 Rust 库测试（另有 10 项默认忽略）、176 项前端检查、20 项分组测试、类型检查、Rust 格式和严格 Clippy。通过 10 个离线配置场景和 4 种模拟更新流程。技能格式、上一版公开五个附件回下载与验签通过，能拦截额外附件、校验和不符、清单平台或地址错误和缺少兼容性提示。
- **仅本机** 项目根目录的 `AGENTS.md` 增加强制读取打包技能的入口。发布提交限 Apple 芯片 Mac 客户端和配套文档、工具。签名、公证和线上验证见上传日志。

### 2026-12-27 21:11 · Codex · 准备发布合并后的 v1.0.97 Apple 芯片 Mac 版

- **分支** `feat/group-setup`
- **改动** 在 `docs/releases/v1.0.97-macos.1.md` 说明六款软件的默认选模变化、升级步骤与 Intel 停止支持安排。发布快照只使用已合并的客户端代码，未包含本地尚未提交的登录、权限和设计文件。
- **验证** 已核对上一个 Mac 版本、远端分支和四处产品版本信息。签名、公证和公开更新验证见上传日志。

### 2026-12-27 20:59 · Codex · 合并 TF49 v1.0.97 的 Apple 芯片 Mac 客户端改动

- **分支** `feat/group-setup`
- **改动** 合并 TF49 主分支并处理 31 个文件冲突。六款软件根据各自的兼容目录优先使用指定模型、推荐模型和稳定对话模型。ChatGPT 与 Codex CLI 推荐 `gpt-6.3-astra`，Cursor 无配置时默认使用 `claude-sonnet-5-5`。保留本仓库的账号流程、首页、SVIP 分组倍率、Mac 更新来源与签名校验。
- **文件** `src/lib/modelSelection.ts`、分组配置和模型目录相关模块、Rust 默认模型、版本信息、测试及中英文说明。
- **验证** 合并版通过 597 项 Rust 库测试、172 项前端检查。带入本机尚未提交的登录和权限改动后通过 602 项 Rust 库测试和 176 项前端检查。两轮均通过 18 项分组测试、类型检查、前端生产构建、Rust 格式和严格 Clippy 检查，各有 10 项 Rust 测试默认忽略。
- **范围** 按本机交付约定保留原有网站、其他平台逻辑和发布流程。本次仅本地合并，未打包或发布。

### 2026-12-27 04:59 · Codex · 准备 Apple 芯片 Mac 第 8 版发布

- **分支** `feat/group-setup`
- **改动** 汇总首页分组名称、长名称提示和会员实时倍率修复。在 `docs/releases/v1.0.94-macos.8.md` 说明升级步骤及 Intel 停止支持安排。发布快照仅包含本轮 Mac 改动和对应测试、日志及说明。
- **验证** 已核对第 7 版标签、最新版及 TF49 已有合并请求。正式发布验证结果见上传日志。

### 2026-12-27 04:55 · Codex · 修复 Apple 芯片 Mac 首页误报暂无 SVIP 分组优惠

- **分支** `feat/group-setup`
- **改动** 第 7 版首页依赖缓存中成对的原价和会员价，会员价表为空时会过滤所有分组。首页改用选组窗口的账号可用分组及生效倍率，按倍率升序展示，标出有效分组数。仅返回名称的旧接口保留会员费率回退。区分空权限、未确认和查询失败，五分钟后刷新，后台时延至窗口聚焦再查。未修改计费或配置逻辑。
- **文件** `src/components/workbench/HomeBanner.tsx`、`src/components/workbench/desk-home.css`、`scripts/test-frontend-security.mjs`。
- **验证** 只读核对已安装的 `macos.7`，复现首页刷新仍空、选组窗口可见 22 项。前端生产构建、类型检查、176 项前端检查和 15 项分组测试通过。用已观察到的倍率和空会员价表离线回放，在两种普通外观和六款会员皮肤下完成 40 组检查。
- **仅本机** `output/Mac-首页/会员分组倍率-*.png` 为回放截图，账号信息为示例。本次未打包、安装或发布。

### 2026-12-27 04:32 · Codex · Apple 芯片 Mac 首页卡片常显所选分组，会员只看实际倍率

- **分支** `feat/group-setup`
- **改动** 六款软件的已配置卡片分行显示分组和模型。长分组名单行省略，悬停或键盘聚焦可查看全名。使用账号列表和本地配置核对分组，旧绑定只在本机比对已缓存的密钥，无法确认时不展示。调整低高度窗口间距。SVIP 首页、优惠列表和选组弹窗只展示适用倍率，保留非会员的折扣对比。
- **文件** `src/components/workbench/`、`src/components/InitializationModal.tsx`、`src/lib/{api,groupSetup,tokenKeyFingerprint,useBoundTokenGroup}.ts`、`src-tauri/src/{auth,lib}.rs`、`scripts/test-{frontend-security,group-setup}.mjs`。
- **验证** 前端生产构建、类型检查、173 项前端检查和 15 项分组测试通过。Apple 芯片 Mac 库测试 601 项通过，10 项默认忽略。普通浅色、深色和六款会员皮肤共 40 组离线布局检查通过，覆盖长名称、悬停、键盘提示、按钮位置及倍率显示。未用真实账号联调。
- **仅本机** `output/Mac-首页/卡片分组-*.png` 为模拟数据预览。本次未打包、安装或发布。

### 2026-12-27 04:09 · Codex · 发布 Apple 芯片 Mac 第 7 版并向 TF49 追加分组折扣

- **分支** `feat/group-setup`、`feat/svip-macos-update`
- **改动** 已从独立的发布快照打包并发布 `v1.0.94-macos.7`。在 TF49 原合并请求上同步六个功能和测试文件，保留上游登录、更新地址及签名配置。
- **验证** 公开下载的安装包与更新包一致，已验证两种更新签名、Apple 公证和内嵌折扣对比资源。第 6 版使用的公开接口可发现第 7 版。两边的前端生产构建均通过 11 组模拟界面检查，发布版通过 4 组模拟更新测试。合并请求版本通过类型检查、164 项前端检查、15 项分组测试、严格 Clippy 和 590 项 Rust 库测试，另有 10 项默认忽略。
- **遗留** TF49 合并请求待检查与审核。两个本机安装位置均未覆盖，工作区的登录和用户名修改未包含在本次发布。

### 2026-12-27 04:01 · Codex · 准备 Apple 芯片 Mac 第 7 版发布说明

- **分支** `feat/group-setup`
- **改动** 在 `docs/releases/v1.0.94-macos.7.md` 说明如何查看分组折扣、参考倍率和计费的区别，以及 Apple 芯片和版本限制。发布仅包含本次对比功能、测试和相关说明，保留并行的登录与用户名改动。
- **验证** 已核对第 6 版标签和远端分支。签名、公证和公开下载的结果见上传日志。

### 2026-12-27 03:54 · Codex · Apple 芯片 Mac 普通用户选择分组时可对比 SVIP 折扣

- **分支** `feat/group-setup`
- **改动** 从可用分组接口保留当前倍率和 SVIP 参考倍率。已确认的非会员账号在单个软件和一键配置弹窗中可以看到更低的会员倍率与折数。无有效折扣时保留紧凑列表。参考倍率仅供对比，点击配置仍按原流程重新核验权限。
- **文件** `src-tauri/src/auth.rs`、`src-tauri/src/lib.rs`、`src/lib/api.ts`、`src/lib/groupPricing.ts`、`src/components/InitializationModal.tsx`、`scripts/test-frontend-security.mjs`。
- **验证** 类型检查、前端生产构建、167 项前端检查和 15 项分组测试通过。Apple 芯片 Mac 的 Rust 库测试 600 项通过，10 项默认忽略。模拟账号检查普通浅色、深色、批量选择、会员、搜索、刷新和长名称，未使用真实账号验证线上折扣。
- **仅本机** `output/Mac-首页/分组折扣-*.png` 为示例数据截图。本次未打包、安装或发布。

### 2026-12-27 03:19 · Codex · 发布 Apple 芯片 Mac 第 6 版并更新 TF49 首页改动

- **分支** `feat/group-setup`（`be5c08c4`）、`feat/svip-macos-update`（`31a18d78`）
- **改动** 从独立提交快照打包并发布 `v1.0.94-macos.6`。在 TF49 合并请求原分支上仅同步本次首页与回归测试，保留上游登录、更新源和签名配置。
- **验证** 正式快照通过类型检查、160 项前端测试、15 项分组配置测试、24 组离线布局检查、6 次分组切换与 4 组模拟更新场景。下载公开附件复验应用签名、公证、更新清单、更新包及新版首页资源。第 5 版使用的公开接口已能找到第 6 版。合并请求版本通过类型检查、161 项前端测试、15 项分组测试、生产构建和 24 组离线布局检查。
- **遗留** TF49 合并请求等待检查和审核。检测到两个本机安装位置，未覆盖安装。并行的登录和用户名修改仍留在本地工作区。

### 2026-12-27 03:12 · Codex · 准备普通用户新版首页的 Mac 第 6 版发布说明

- **分支** `feat/group-setup`
- **改动** 在 `docs/releases/v1.0.94-macos.6.md` 标明 Apple 芯片限制、普通与会员账号的首页区别及第 5 版升级方法。发布范围仅含首页及相关测试与说明，保留工作区并行的登录和用户名修改。
- **验证** 已核对上一版标签和远端分支。正式包验证和发布结果见上传日志。

### 2026-12-27 03:08 · Codex · Apple 芯片 Mac 普通账号和 SVIP 共用新版首页

- **分支** `feat/group-setup`
- **改动** 按打包目标启用新版导航、六张软件卡片与一键配置，保留 Bob AI 原标志。普通用户可选浅色和深色，顶部展示可用额度和累计用量。只有已登录且钱包分组确认为 SVIP 的账号才加载会员优惠、皇冠和六款皮肤。分组未确认时保留新版布局。
- **文件** `vite.config.ts`、`src/lib/platform.ts`、`src/App.tsx`、`src/components/workbench/`、`src/components/desk-nav.css`、`src/assets/desk-wave.svg`、`src/lib/api.ts` 的浏览器演示分组、`scripts/test-frontend-security.mjs`。
- **验证** 前端生产构建、类型检查、164 项前端行为检查及 15 项分组配置测试通过。用离线模拟账号验证 8 种外观与 3 种窗口尺寸，检查原版标志、按钮、仅配置已安装软件、专属倍率及分组变化后的显示。另验证钱包读取失败时隐藏会员入口。
- **仅本机** `output/Mac-首页/首页体验.html` 为离线交互预览，使用模拟数据。未打包、替换已安装应用或发布新版本。

### 2026-12-27 02:52 · Codex · Mac 后续仅发布 Apple 芯片版

- **分支** `feat/group-setup`
- **改动** 在第 5 版下载链接前说明已停止支持 Intel Mac。Mac 专用发布流程为手写及自动生成的说明补充提醒，检查更新清单仅包含当前标签的 Apple 芯片归档。安装脚本在联网前识别 Intel，保留 Rosetta 下对 Apple 芯片的识别。
- **文件** `.github/workflows/macos-cloud-release.yml`、`scripts/install-macos.sh`、`docs/releases/v1.0.94-macos.5.md`、两份 README 的 Mac 说明。
- **验证** 公开 Latest 的标签、提交和 5 个附件摘要未变。检查了工作流语法、正式包校验、三种说明来源、三种错误清单及五组模拟硬件信息，未重新打包。
- **仅本机** 在忽略的 `AGENTS.md` 记录后续打包、提交和发布只做 Apple 芯片 Mac。

### 2026-12-27 02:32 · Codex · 准备 Mac 第 5 版的正式发布说明

- **分支** `feat/group-setup`
- **改动** 为已提交的会员首页、额度显示和自动更新补充中文版发布说明，标明适用机型、更新模式与旧版升级路径。两份 README 同步标明生效版本。
- **文件** `docs/releases/v1.0.94-macos.5.md`、`README.md`、`README_ZH.md`。
- **验证** 核对线上第 2 版和本地第 3、4 版记录，确认新标签未占用。发布构建只使用已提交的文件，签名、公证和公开下载结果见上传日志。

### 2026-12-27 02:27 · Codex · Mac 更新默认后台下载，支持一键安装或自动安装

- **分支** `feat/group-setup`
- **改动** Mac 启动和每 6 小时后台检查，下载验签后由标题栏和「设置 → 关于」提供「安装并重启」。窗口隐藏或最小化时尝试发送系统通知。可主动开启自动安装，预检权限不足时保留手动入口。下载不再打断登录，签名异常和安装失败可见，重启失败保留窗口。真正安装期间收到退出请求会等到替换结束。Windows 沿用原流程。
- **文件** `src-tauri/src/{macos_updater,lib,command_access}.rs`、`src/App.tsx`、`src/components/{ForceUpdateModal,MacUpdateStatus,views/SettingsView}.tsx`、`src/lib/api.ts`、`scripts/test-frontend-security.mjs`、中英文 README。
- **验证** 类型检查、前端构建、162 项前端行为、15 项分组、184 项工作流结构检查、Rust 常规测试 599 项、Clippy 及差异检查通过。另跑全部 7 项 Mac 更新测试，用临时签名与临时应用验证拒绝篡改、断网后安装、权限不足回退及自动替换。离线模拟普通版、会员版及登录输入时的更新流程。
- **遗留** 已验证的安装包仅在当前进程暂存，未安装就退出会重新下载。未在真实桌面触发系统通知、授权或重启，未覆盖用户应用、打包或发布。
- **提交范围** 会员界面与额度、Mac 更新分别提交。上面的验证包含并行登录代码。独立检出的提交沿用原登录逻辑，强制登录、用户名预填以及对应的命令白名单保留在工作区。两份独立快照均通过类型检查、构建与 15 项分组测试，前端行为分别通过 150 和 158 项。最终快照通过 594 项 Rust 常规测试和 7 项 Mac 更新专项测试。

### 2026-12-27 02:13 · Codex · SVIP 首页改为三列两行，按安装状态一键配置软件

- **分支** `feat/group-setup`
- **改动** 保留动态 Bob AI 标志，六款会员皮肤共用新的接入页，显示余额、已授权分组的优惠和安装统计。区分已配置、待配置、未安装和检测异常，可手动重试。「一键配置所有软件」一次选组，只对检测到的软件执行原有批量配置和复核。会员导航新增使用日志与设置，个人中心将余额与会员卡并排。普通账号保留原页面。
- **文件** `src/App.tsx`、`src/components/workbench/`、`src/components/account/`、`src/components/views/{WorkspaceView,UserCenterView}.tsx`、会员主题及导航样式、`scripts/test-frontend-security.mjs`。
- **验证** TypeScript、Vite、154 项前端行为检查、15 项分组测试及差异检查通过。离线模拟六款皮肤在 900×600 至 1440×900 的四种窗口尺寸下首屏均能显示六张卡和主按钮。检查了检测异常恢复、残留配置、批量名单、普通用户与会员切换，并更新本机皮肤预览。
- **遗留** 使用模拟账号和模拟软件状态，未对真实软件执行批量写入，未打包安装或发布。

### 2026-12-27 02:02 · Codex · 统一 1∶1 额度显示，按 SVIP 分组自动切换六款黑金皮肤

- **分支** `feat/group-setup`
- **改动** 钱包、托盘、使用日志和 CSV 按每元对应一美元额度折算，保留每美元 50 万点。分组优惠仅对已确认的 SVIP 账号展示，不重复折扣。保留 Bob AI 蓝色标志，会员按账号记住皮肤，退出恢复普通主题。钱包未确认时不再误显零余额，刷新日志更新截止时间。版本信息移入标题栏，窄卡片把配置状态移到名称下方。
- **文件** `src-tauri/src/auth.rs`、`src/lib/{quotaDisplay,membership,groupPricing,svipSkins,api}.ts`、应用入口、主题、钱包、日志、分组选择、设置与接入组件、`src/svip.css`、`src/assets/skins/`、前端行为测试。
- **验证** TypeScript、Vite、前端行为 152 项、分组 15 项、Rust 库 596 项及差异检查通过，Rust 另有 10 项跳过。离线模拟检查六款皮肤、身份切换、普通费率与会员优惠、日志明细及 CSV。按三种窗口尺寸审查七个页面。
- **遗留** 皮肤对比与布局审查文件仅保存在本机。四个页面的大布局为建议稿。未联调真实会员与线上扣费，未将本次改动打包、安装或发布。

### 2026-12-27 01:25 · Codex · 准备发布 Mac 钥匙串修复版

- **分支** `feat/group-setup`
- **改动** 补充 [v1.0.94-macos.2 发布说明](releases/v1.0.94-macos.2.md)，说明升级后钥匙串访问、账号恢复和原地替换步骤。
- **验证** 核对本次构建所用的 4 个源码和依赖文件，校验值与工作区一致。DMG、更新包和本机实测的应用内容一致。两份更新签名、下载地址、Apple 公证票据和 Gatekeeper 检查均通过。

### 2026-12-27 01:09 · Codex · Mac 恢复登录及清理旧会话不再连续请求钥匙串密码

- **分支** `feat/group-setup`
- **改动** Mac 更新签名后，登录时清理旧凭据也可能触发钥匙串读取。账号登录、刷新、缓存读写和清理操作在互斥锁内临时关闭交互，结束后恢复原状态。没有权限时按访问失败处理，无法恢复的会话仍需重新登录。旧条目清理失败不阻断新登录。重启后验证并复用受保护的凭据引用，仍更新会话代次并回读文件。刷新未改变凭据时只保存账号元数据。
- **文件** `src-tauri/src/auth.rs`、`src-tauri/src/secret_storage.rs`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`。
- **验证** 591 项 Rust 库测试通过、10 项按标记跳过。另跑 4 项 Mac 更新测试、142 项前端行为检查、15 项分组测试、类型检查、工作流检查、Rust 格式与 Clippy 均通过。独立测试钥匙串拒绝访问时未弹窗，授权条目读写和清理正常。应用与 DMG 均经 Developer ID 签名、Apple 公证和票据验证，Gatekeeper、更新签名与校验和检查通过。
- **实机** 只原地更新了个人应用程序目录的副本。三次启动均未观察到钥匙串弹窗。首次自动登录，第二次托盘显示未登录，本地会话仍在，具体刷新失败原因未确认。第三次未重新输入密码，界面和托盘均恢复登录。未主动退出真实账号测试重新登录。
- **范围** 本机打包为 `v1.0.94-macos.2`，未发布到 GitHub。没有变更用户钥匙串权限或 ChatGPT 登录配置逻辑。

### 2026-12-27 00:23 · Codex · 六款客户端改为选择分组，连续两次核对本地配置后才显示成功

- **分支**：`main`
- **改动**：首页、批量、设备管理和六个客户端面板共用分组选择窗口。当前账号的可用分组经客户端限制过滤后显示，选中即重新检查权限，复用或创建该组密钥，从 `api.bob-api.com` 获取完整对话模型目录，自动匹配并写入。没有完整目录或兼容模型时保留原设置。WorkBuddy 先备份再替换自定义模型，DeepSeek Harness 核对落盘路由、协议、密钥引用及默认模型。最多读三轮，连续两轮一致才记录绑定。批量重试只重写失败项。
- **文件**：`src/App.tsx`、`src/components/`、`src/lib/{groupSetup,quickConfig,verifyQuickConfig,workbuddyQuick,dshQuickPayload}.ts`、`src/types.ts`、`src-tauri/src/` 下的授权、网关、模型目录与客户端配置模块、前端及中转回归脚本、`package.json`、中英文 README。
- **验证**：前端行为检查 142 项、分组配置 15 项、Rust 库测试 587 项通过，Rust 另有 10 项忽略。TypeScript、Vite、Rust 格式和 Clippy、工作流检查、Codex 两平台 20 个回环用例及差异检查通过。离线渲染验证搜索、点击、回读成功及失败。macOS 本地构建已原地安装并重启，校验了签名和安装内容。实机 WorkBuddy 显示配置成功，主文件中 7 个自定义模型均指向新网关，未见旧服务商名称。
- **遗留**：其余客户端使用模拟回读和隔离测试，未在用户环境中批量改写。自动核对不发送模型对话请求。该构建使用本地签名，覆盖后 macOS 仍可能重新请求钥匙串授权。未发布。

### 2026-12-27 00:03 · Codex · 统一一键配置分组，拦截不可用密钥和不完整列表

- **分支**：`main`
- **改动**：首页单项、重新配置和批量配置统一核对当前账号的实时授权，默认用 `auto`，按客户端优先复用同组有效密钥。授权不足、密钥停用或过期、额度耗尽、读取失败和列表未收齐时停止自动创建，界面提示具体原因。核对缓存里的绑定、账号和分组，切组前重新确认权限。WorkBuddy 选中无密钥模型或删除最后一项时清空旧凭据，保存后按目标模型回读。WorkBuddy 和 DeepSeek Harness 获取模型时遇到明确的授权拒绝会停止写入。
- **文件**：`src-tauri/src/{auth,workbuddy}.rs`、`src/lib/{quickConfig,tokenStatus,api,dshQuickPayload,workbuddyQuick}.ts`、`src/components/` 的首页、批量配置、密钥选择、分组监控、初始化和 WorkBuddy 面板、`scripts/test-frontend-security.mjs`、中英文 README。
- **验证**：Rust 库测试 582 项通过、10 项忽略，前端行为检查 144 项通过。Rust 格式、Clippy、类型检查、构建与差异检查通过。离线检查两种窗口尺寸。macOS 本地构建已原地安装并启动，核对了签名、进程路径和前端产物。首次覆盖后两次手动刷新余额均成功，登录完成后观察超过 10 分钟未发现额外的钥匙串访问。
- **遗留**：使用本地临时签名，重新构建后系统仍可能要求授权读取已有凭据。分组和创建流程使用模拟数据验证，未用真实账号创建密钥或调用模型，未发布。

### 2026-12-26 23:46 · Codex · WorkBuddy 不再回填已删除的模型，减少账号刷新时的钥匙串访问

- **分支**：`main`
- **改动**：读取 WorkBuddy 时以主配置为准，不从兼容目录或备份补回删除项。明确保存时分别处理各目录并备份、回读和校验。一键配置在取得完整清单后替换旧的自定义模型，保留内置项。清单缺失、分页未完或单项设置时只更新目标模型。刷新账号资料和切换所选密钥时沿用已保护的凭据引用，保留登录、会话恢复和凭据轮换时的安全校验。
- **文件**：`src-tauri/src/{workbuddy,lib,model_fetch,auth,secret_storage}.rs`、`src/lib/{api,workbuddyQuick}.ts`、`src/components/` 下的配置面板、批量入口及测试对话框、`scripts/test-frontend-security.mjs`、`README.md`、`README_ZH.md`。
- **验证**：Rust 库测试 573 项通过、10 项忽略，前端安全检查 137 项通过，格式、Clippy、类型检查和前端构建通过。模拟钥匙串不可用时连续刷新资料 20 次，凭据引用未改变。离线检查两种窗口尺寸的配置提示。本地 macOS 测试包通过签名校验。
- **遗留**：未启动测试包或调用真实模型，未用正式签名版本实测 macOS 钥匙串弹窗次数。未发布。

### 2026-12-26 22:41 · Codex · 恢复优先使用原始备份，缺失时回到默认连接，保存后回读核对

- **分支**：`main`
- **改动**：参考 CC Switch 的 Codex 与 Claude 官方预设，缺少首次接管快照时只移除可识别的接入设置，保留用户的模型、MCP 和其他自定义项。WorkBuddy 与 DeepSeek Harness 同步处理无备份恢复和多文件写入。修正 Cursor 把原生预览地址误判为接入补丁的问题，缺少 Glass 备份时先尝试本地还原，macOS 上必要时从同版本官方安装包读取文件并核对签名清单。保存、删除和恢复后重新读取目标文件，另核对状态库、凭据及连接服务。单项和批量操作区分成功、跳过和失败，显示具体错误，浏览器预览不再模拟保存成功。
- **文件**：`src-tauri/src/` 下的 `safe_fs.rs`、`reset.rs`、各客户端、凭据和应用路径模块，新增 `cursor/official.rs`，更新 Cargo 依赖、`src/components/`、`src/lib/`、`src/types.ts`、前端测试及中英文 README。
- **验证**：Rust 564 项通过、10 项默认跳过。另单独验证两项 Cursor 安装包测试，macOS 3.27.14 临时副本分别缺少 Glass 备份和全无备份时，恢复的三个文件均与官方包逐字节一致。前端 133 项、类型检查、渲染端构建、工作流检查、Rust 格式、Clippy 和差异检查均通过。本地桌面开发版已启动。
- **遗留**：未在真实账号或钥匙串上执行恢复，未验证 Windows 与 Linux 原生环境。非 macOS 上若无法从本地可靠还原 Cursor 核心文件，会提示使用同版本官方安装程序修复。

### 2026-12-26 22:06 · Codex · 合并上游 1.0.94 的公告、令牌切组和 macOS 登录恢复功能

- **分支**：`main`
- **改动**：对齐 TF49 主线至 `8ef0172e`，补充公告中心与发布后台、令牌切组回读校验、模型和分组限制、订阅错误提示、账号密钥节点约束、ChatGPT 旧配置迁移及 macOS 钥匙串登录恢复。公告按产品版本匹配，Mac 更新仍按本仓库的完整构建号验签。保留本地免登录手动配置、保存与测试分离、Claude 桌面版和 Codex CLI 入口。同步中英文官网、教程和版本记录，Apple 芯片下载仍使用本仓库。
- **文件**：`src/App.tsx`、`src/components/`、`src/lib/`、`src-tauri/src/`、`server/`、`scripts/`、`website/`、版本配置、README 与公告发布指南。
- **验证**：TypeScript、前端构建、原生开发构建、Rust 格式和 Clippy、发布工作流检查均通过。前端 119 项通过，Rust 常规测试 541 项通过、8 项按标记跳过。另用临时应用通过签名更新安装测试，验证两种架构 DMG、错误签名和篡改拒绝。20 个 Codex CLI 本地请求场景、临时数据库与浏览器的公告发布/已读/离线/重连、两种登录状态首页、中英文下载页与镜像校验均通过。
- **遗留**：未改动真实钥匙串或登录项，未在真实账号上切组，未跑 Windows 原生环境和云端签名公证。未部署网站或公告服务，未发布新安装包。

### 2026-12-07 14:23 +07:00 · Codex · 审查首页的保存与测试流程

- **分支**：`feat/home-apply-and-test` → `main`，见 [PR #4](https://github.com/d100000/AI-Helper/pull/4)。
- **改动**：修复批量窗口关闭或账号切换后仍可能写入旧密钥的问题。首页用实际保存的模型、地址和协议测试；WorkBuddy 测试采用只读入口，模型列表获取失败时保留已有模型。批量部分成功时只提示重启已保存的客户端。中英文 README 补充了新旧版本的操作差异。
- **文件**：首页卡片及单项、批量配置弹窗，`src/lib/` 的测试与模型选择逻辑，Rust 的路径检测、WorkBuddy 配置与只读文件访问，以及前端和 Rust 回归用例。
- **验证**：本机前端行为测试 105 项通过，TypeScript、工作流检查、渲染器构建、Rust 格式检查和全目标 Clippy 均通过。Rust 库测试 518 项通过，7 项按标记跳过。合并前 GitHub 的 6 项检查全部通过，覆盖 Windows、macOS 和 Linux，以及 macOS 签名更新和 DMG 回归测试。[查看 CI 结果](https://github.com/d100000/AI-Helper/actions/runs/47771921663)
- **遗留**：本轮使用模拟 IPC 和临时配置验证，未用真实账号调用付费模型，未在打包应用中操作 Claude 桌面版。

### 2026-12-05 15:25 · Claude · 配置不再等测试通过；首页卡片加「测试接口」；Claude 桌面版单独一张卡

- **分支**：`feat/home-apply-and-test`（从 `main` 的 `1e10a5fc` 拉出），未提交、未推送。
- **改动**：
  - **保存和测试拆开。** 之前一键配置、高级面板保存、「全部配置」都要先发一次真实请求，通过了才写配置。有些模型只接受软件本身发来的请求（服务器回 403「只接受 Claude Code 这类客户端」），在这里永远测不通，配置就写不进去，卡片还会误报「登录失效」。现在 `TerminalTestModal` 多了 `mode`：`apply`（默认，高级面板也走这个）只写配置、不发请求；`test` 只发一次请求、不写任何东西。`apply` 写完后弹窗里有一个可选的「测试接口」按钮，它的结果只显示在弹窗里，失败也不影响已写入的配置。`BatchTerminalModal` 同样只写不测。保存命令本来就不要求测试凭证，所以后端没有改动。
  - **首页卡片加「测试接口」。** 已配置的卡片多一个链接，用已保存的地址、密钥和模型测一次（不需要当前登录着账号；Claude Code 模型名末尾的 `[1m]` 发请求前去掉）。测试没通过时卡片主按钮保持「打开」不变，只把那句话换成原因，旁边给「重新测试」；有更合适的下一步时主按钮才换成它。
  - **失败原因分类。** `classifyTestFailure` 多收一个 `detail`（后端只把服务器的错误正文放在「错误详情:」那行日志里，弹窗把它截下来传进去），先识别「只接受自家客户端」这种 403，告诉用户直接在软件里试。其余 401 / 403 的下一步从「重新登录」改成「重新配置」：测试用的是已保存的密钥，重新配置会从账号换上可用的，没登录时它会先引导登录。
  - **区分命令行版和桌面版。** 首页那张 Claude Code 卡一直是命令行版，「打开」启动的是终端里的 `claude`。现在副标题以「命令行版」开头，按钮写成「在终端里打开 Claude Code」；装了 Claude 桌面版时旁边多一张「Claude App」说明卡，写明它只用官方账号、这里配置的模型对它不生效，只有一个「打开 Claude App」按钮。新增后端命令 `open_claude_desktop`（macOS 上按 Bundle ID 调系统的「打开」，从不结束进程）。这张卡不在 `agents` 里，不计入已配置数量、托盘和「全部配置」。卡片标题很窄，长名字会被截断，所以区分词放在副标题开头和按钮上，没有放进标题。
- **文件**：`src/components/TerminalTestModal.tsx`、`src/components/workbench/AgentMatrixLobby.tsx`、`AgentCard.tsx`、`BatchTerminalModal.tsx`；`src/lib/testFailure.ts`、`api.ts`、`dshQuickPayload.ts`、`workbuddyQuick.ts`；`src/components/DshPanel.tsx`、`ConfigConfirmStep.tsx`、`AppPathsPanel.tsx`（文案）；`src-tauri/src/app_paths.rs`、`lib.rs`；`scripts/test-frontend-security.mjs`
- **验证**：类型检查通过；前端行为测试 92 项通过（新增 7 项：保存不发请求、测试不写配置、批量配置不测、首页两种模式、桌面版卡片只会被打开、卡片的测试状态、说明卡）；工作流检查通过；`cargo fmt --check`、clippy（`-D warnings`）通过，Rust 单元测试 517 项通过。在浏览器预览（模拟数据，窗口 1040×680）里点过：测试通过、测试 403 失败、失败后重新配置成功、高级面板保存后再测。**没有**在真实桌面应用里对着真实服务验证，也没有在真实应用里点「打开 Claude App」（只确认了本机能按 Bundle ID 找到它）。
- **遗留**：
  - 这台电脑 3000 端口被别的项目占用，浏览器预览用的是 3100。
  - `website/` 下的教程和 `llms-full.txt` 还写着「先做连通性测试再写入」，没有改。下一个 macOS 版本的发布说明（`docs/releases/`）也还没写。
  - DeepSeek Harness 面板以前靠保存前的测试拦住「模型不在 Key 当前分组」的情况，现在只剩面板上的黄色提示，不再拦截。
  - 让 Claude 桌面版本身用上配置的模型（它的第三方推理配置）没有做，需要先调研。
- **仅本机**：`CLAUDE.md` 里两句关于「先测试再保存」的说明已改成现在的做法；`AGENTS.md` 里同样的那句（"runs a real streaming connection test first"）没有动，Codex 接手时请自己核对。`.claude/launch.json` 加了一个 3100 端口的浏览器预览配置。

### 2026-12-05 01:34 +07:00 · Codex · 收录同类配置工具调研

- **分支**：`codex/configuration-tool-research`，合并目标和最新状态见 [PR #3](https://github.com/d100000/AI-Helper/pull/3)。
- **改动**：收录一份中文报告和五份来源笔记，便于核对产品建议与原始观察。公开版代理笔记将涉及第三方客户端拦截和凭据的操作细节概括为功能对比，原稿已在本机备份。
- **文件**：`reports/`、`research_notes/`、`docs/EDIT_LOG.md`。
- **验证**：在全新克隆中确认六份文档、两款工具的入口和共享日志齐全。已读取六份 Markdown 文件，573 处引用均为 HTTPS 链接。未逐条检查外站是否在线。

### 2026-12-05 01:32 +07:00 · Codex · 新克隆可从 Claude Code 和 Codex 接手同一份日志

- **分支**：本地 `main`，交接文档随合并请求上传。
- **改动**：给 Claude Code 增加随仓库分发的项目规则，沿用 Codex 的 `edit-log` 技能；贡献指南和两款工具都指向本页。补充同一目录、不同工作树和跨机器接手时的同步步骤。
- **文件**：`.claude/rules/edit-log.md`、`.gitignore`、`CONTRIBUTING.md`、`docs/EDIT_LOG.md`。
- **验证**：在隔离的 Git 仓库中，Codex CLI 的 `skills/list` 识别并启用了本仓库的 `edit-log`；空仓库对照为零。已检查交接链接、公开文件和七个本机私有路径的 Git 忽略规则。
- **遗留**：Claude Code 的入口已做文件与链接检查，尚未在其 CLI 中做会话验证。

### 2026-12-05 01:30 · Claude · 新增编辑日志和 edit-log Skill

- **分支**：main
- **改动**：新增本文件，补录了这个 fork 到目前为止的提交和上传记录。新增 `.agents/skills/edit-log/SKILL.md`，规定每次修改后加一条编辑记录、每次上传后加一行上传记录。
- **文件**：`docs/EDIT_LOG.md`、`.agents/skills/edit-log/SKILL.md`
- **仅本机**：`CLAUDE.md` 和 `AGENTS.md` 各加了一条指向本日志的规则；`.claude/skills/edit-log` 和 `.codex/skills/edit-log` 是指向上面那个 Skill 的软链接。这四处都被 `.gitignore` 忽略，换一台电脑或换一个工作目录需要重新建。
- **验证**：软链接能读到同一份 `SKILL.md`。没有在 Codex 里实际运行确认它能发现这个 Skill。

### 2026-12-05 00:10 · Claude · 不再把 Claude 桌面版当成命令行版 Claude Code

- **分支**：`fix/claude-desktop-detection`，已快进合并到本地 main（`951ce88b`）
- **改动**：Claude 桌面版和它自带的那份 Claude Code 进程名都是 `claude`，之前会被认成正在运行的命令行版，首页卡片因此显示「打开」，点了报「未找到 Claude CLI 安装路径」，「重新打开」还会把桌面版关掉。现在桌面版的路径不参与命令行版的进程匹配、保存路径和启动，另外单独报告为 `claude_desktop`（只用于提示）。首页卡片只有在软件真的能启动时才显示「打开」，磁盘上留有配置文件不再算已安装（Claude Code、ChatGPT/Codex、WorkBuddy、DeepSeek Harness）。只装了桌面版时，Claude Code 卡片会说明需要另外安装命令行版，并给安装指南。
- **文件**：`src-tauri/src/app_paths.rs`、`process_manager.rs`、`claude.rs`；`src/components/workbench/AgentMatrixLobby.tsx`、`AgentCard.tsx`；`src/lib/api.ts`、`src/types.ts`；`scripts/test-frontend-security.mjs`
- **验证**：Rust 517 个测试通过，前端 85 项通过（新增 2 条首页回归测试），类型检查、clippy、`cargo fmt` 通过。在只装了桌面版的 Mac 上，修复前探测结果是「正在运行的 Claude Code」，修复后是「未找到」。
- **遗留**：没有在打包后的应用里点过；Windows 上桌面版的路径特征来自文档，没有实测。这个修复不在任何已发布的版本里。只装了桌面版的用户仍然不能在 Claude 桌面版里用网关，那需要另外做（在终端里启动桌面版自带的 Claude Code，或给桌面版写第三方推理配置），都还没开始。

### 2026-12-01 21:20 · Claude · GitHub API 不通时自动更新仍能工作

- **分支**：`fix/macos-update-fallback`（`afe5d71e`），没有合并
- **改动**：检查更新时 `api.github.com` 失败，改为回退到带签名的 `releases/latest/download/latest.json`；静默检查失败后 15 分钟重试，不再等 6 小时。
- **文件**：`src-tauri/src/macos_updater.rs`、`src/components/ForceUpdateModal.tsx`
- **遗留**：已推送但没有 PR，没跑过 CI。已发布的 v1.0.88-macos.7 不含这个回退，连不上 `api.github.com` 时检查更新会静默失败。

### 补录：2026-11-27 至 2026-11-29（来自 git 历史）

这些提交发生在本日志建立之前，只有提交说明，没有当时的验证记录。「未署名」表示提交里没有写是谁改的。

| 提交时间 | 谁 | 提交 | 改动 |
| --- | --- | --- | --- |
| 11-29 16:28 | 未署名 | `e779caff` | 打包测试改用真正的 Node 读取测试数据 |
| 11-29 16:19 | 未署名 | `a345c5ab` | 手动运行云端发布时，需要明确选择才共享测试产物 |
| 11-29 16:17 | 未署名 | `007f143f` | 新增云端发布流程：在 GitHub 上构建、签名、公证 macOS 版 |
| 11-29 15:51 | 未署名 | `d26701d8` | macOS 版从本仓库的 GitHub Releases 自动更新，更新清单带签名校验 |
| 11-29 13:33 | Claude | `671560cb` | 发布说明按实际发布的构建命名（v1.0.88-macos.6） |
| 11-29 13:15 | Claude | `a1548391` | 技能广场：给 WorkBuddy、Codex、Claude Code、DeepSeek Harness 一键添加技能 |
| 11-29 13:15 | Claude | `ed23324a` | 托盘显示状态和余额；配置失败时给出下一步按钮 |
| 11-29 02:30 | Claude | `4060a23d` | 首页显示版本和构建时间；配置成功后给出确认 |
| 11-29 01:09 | Claude | `980cbad4` | 每个客户端都写入模型真实的上下文窗口 |
| 11-29 01:09 | Claude | `92331c10` | WorkBuddy 模型同步、环境变量冲突检查、新版本提示、更易懂的报错 |
| 11-28 15:28 | Claude | `7ad67719` | 本仓库开始发布自己的 Apple Silicon 构建（`-macos.N` 标签） |
| 11-28 15:09 | Claude | `1414a0a2` | 社区入口（QQ、微信、抖音）改为后台可配置 |
| 11-28 15:09 | Claude | `172b3152` | 首页列出全部 WorkBuddy 模型、官方下载链接，列表默认展开 |
| 11-28 15:09 | Claude | `26d02ab6` | 配置 Claude Code 后跳过它首次启动的登录流程 |
| 11-28 15:09 | Claude | `0124f01b` | macOS 上按应用包识别 WorkBuddy |
| 11-28 13:03 | Claude | `5ffe6309` | Codex 在 macOS 上能拿到 API key；去掉被忽略的 `api` 字段 |
| 11-28 13:03 | Claude | `3dcbe75a` | 面向新手的首页；每款软件可以单独恢复为官方 |
| 11-27 22:46 | 未署名 | `3f1ef9d1` | 简化 macOS 下载和安装说明 |
| 11-27 22:40 | 未署名 | `f2ebbd6b` | 新增 macOS 命令行安装脚本 |

## 上传日志

新的在上。记录 push、标签、Release 和发布流程的运行，包括失败的。

<!-- UPLOAD-LOG:新记录作为表格的第一行，加在表头分隔行的下面 -->

| 时间 | 谁 | 动作 | 目标 | 提交 | 结果 |
| --- | --- | --- | --- | --- | --- |
| 2026-12-29 19:34 | Codex | 发布流程 | `v1.0.97-macos.2` 公开复核 | `68754e9b` | Latest 页面、兼容性提示及下载链接正确。五个公开附件的 SHA-256 与本地一致，清单仅含 darwin-aarch64。上一版更新模块在线识别新版，核对说明并验签清单和归档。未触发通用或重复云构建。 |
| 2026-12-29 19:33 | Codex | Release | [v1.0.97-macos.2](https://github.com/d100000/AI-Helper/releases/tag/v1.0.97-macos.2) | `68754e9b` | 已正式发布并设为 Latest。仅提供 Apple 芯片 Mac 的 DMG、应用内更新归档、清单、清单签名和 SHA-256 文件，附中文说明。 |
| 2026-12-29 19:33 | Codex | 标签 | `v1.0.97-macos.2` | `68754e9b` | GitHub 标签已指向本次发布提交，原标签保持不变。 |
| 2026-12-29 19:33 | Codex | Release | `v1.0.97-macos.2` 草稿 | `68754e9b` | 中文说明、目标提交和五个附件的文件名、大小及 SHA-256 与本地一致。 |
| 2026-12-29 19:32 | Codex | push | `origin/feat/group-setup` | `68754e9b` | 已推送 Mac 配置错误指引、项目发布技能及说明。仅构建 arm64，应用和 DMG 均通过 Apple 公证与 Gatekeeper，更新清单和归档验签通过。 |
| 2026-12-27 04:08 +08:00 | Codex | PR | [TF49/AI-Helper#44](https://github.com/TF49/AI-Helper/pull/44) | `72088f92` | 已更新原请求的标题和说明，复核最新提交和目标 `main`，无冲突，等待上游检查和审核。插件无编辑权限，已用 GitHub CLI 完成 |
| 2026-12-27 04:08 +08:00 | Codex | push | [feat/svip-macos-update](https://github.com/d100000/AI-Helper/tree/feat/svip-macos-update) | `72088f92` | 第 7 版发布并公开下载验证后推送分组折扣及测试，核对远端提交和六个文件的改动一致 |
| 2026-12-27 04:07 +08:00 | Codex | 发布流程 | [Mac 云端构建](https://github.com/d100000/AI-Helper/actions/runs/52001765416) | `7a33656d` | 第 7 版已使用本机签名和公证的五个附件，已取消同一标签自动排队的重复 Mac 打包 |
| 2026-12-27 04:07 +08:00 | Codex | 发布流程 | [标签检查](https://github.com/d100000/AI-Helper/actions/runs/52001765504) | `7a33656d` | 标签检查成功，通用打包和发布任务全部跳过 |
| 2026-12-27 04:07 +08:00 | Codex | Release | [v1.0.94-macos.7](https://github.com/d100000/AI-Helper/releases/tag/v1.0.94-macos.7) | `7a33656d` | 已设为 Latest，已核对公开页面的 Intel 停止支持提醒。公开回下载五个附件，验证哈希、更新签名、Apple 公证、Gatekeeper、arm64 架构和内嵌折扣对比页面。安装包和更新包内的应用一致，第 6 版使用的公开接口已能发现更新 |
| 2026-12-27 04:07 +08:00 | Codex | tag | [v1.0.94-macos.7](https://github.com/d100000/AI-Helper/tree/v1.0.94-macos.7) | `7a33656d` | 已核对第 7 版远端标签与发布分支提交一致 |
| 2026-12-27 04:02 +08:00 | Codex | push | [feat/group-setup](https://github.com/d100000/AI-Helper/tree/feat/group-setup) | `7a33656d` | 已推送 Apple 芯片 Mac 分组折扣和第 7 版说明。核对远端提交与本地一致，发布快照通过类型检查、163 项前端检查、15 项分组测试及 595 项 Rust 库测试，另有 10 项默认忽略 |
| 2026-12-27 03:19 +08:00 | Codex | PR | [TF49/AI-Helper#44](https://github.com/TF49/AI-Helper/pull/44) | `31a18d78` | 已更新原请求标题和说明，确认目标 `main`，开放、无冲突、等待上游检查和审核。插件编辑权限不足，改用 GitHub CLI 完成并复核 |
| 2026-12-27 03:19 +08:00 | Codex | push | [feat/svip-macos-update](https://github.com/d100000/AI-Helper/tree/feat/svip-macos-update) | `31a18d78` | 正式版发布并完成公开校验后，将首页和相关测试追加到 TF49 合并请求分支，核对远端 SHA 一致 |
| 2026-12-27 03:18 +08:00 | Codex | 发布流程 | [Mac 云端构建](https://github.com/d100000/AI-Helper/actions/runs/51995937388) | `be5c08c4` | 正式版已有本机签名、公证的五个附件，已取消标签自动排队的重复 Mac 构建 |
| 2026-12-27 03:18 +08:00 | Codex | 发布流程 | [标签检查](https://github.com/d100000/AI-Helper/actions/runs/51995937331) | `be5c08c4` | 版本检查通过，通用打包和发布任务全部跳过 |
| 2026-12-27 03:18 +08:00 | Codex | Release | [v1.0.94-macos.6](https://github.com/d100000/AI-Helper/releases/tag/v1.0.94-macos.6) | `be5c08c4` | 已设为 Latest。公开接口能发现第 6 版，页面已标明 Intel 停止支持。五个附件回下载校验通过，DMG 和更新包中应用一致，核对 Apple 签名、公证、arm64 架构、更新签名和内嵌首页资源 |
| 2026-12-27 03:18 +08:00 | Codex | tag | [v1.0.94-macos.6](https://github.com/d100000/AI-Helper/tree/v1.0.94-macos.6) | `be5c08c4` | 发布时创建，已核对远端标签和本地提交一致 |
| 2026-12-27 03:13 +08:00 | Codex | push | [feat/group-setup](https://github.com/d100000/AI-Helper/tree/feat/group-setup) | `be5c08c4` | 已推送 Apple 芯片 Mac 共用首页和第 6 版说明，核对远端提交一致，发布快照通过类型、160 项前端和 15 项分组配置测试 |
| 2026-12-27 02:53 +08:00 | Codex | push | [feat/group-setup](https://github.com/d100000/AI-Helper/tree/feat/group-setup) | `166b5aae` | 已推送 Apple 芯片 Mac 的安装检查、发布提醒和说明，核对远端分支一致，保留第 5 版标签和原附件 |
| 2026-12-27 02:50 +08:00 | Codex | Release | [v1.0.94-macos.5](https://github.com/d100000/AI-Helper/releases/tag/v1.0.94-macos.5) | `6756c908` | 已在下载链接前添加停止支持 Intel Mac 的提示，仍是 Latest，未替换任何附件 |
| 2026-12-27 02:40 +08:00 | Codex | 发布流程 | [macOS Cloud Release](https://github.com/d100000/AI-Helper/actions/runs/51991214480) | `6756c908` | 正式包已发布，取消同标签触发的重复构建。公开下载 5 个附件，摘要、更新签名、公证、Gatekeeper 和两份应用内容核对通过 |
| 2026-12-27 02:39 +08:00 | Codex | 发布流程 | [Release](https://github.com/d100000/AI-Helper/actions/runs/51991214452) | `6756c908` | 标签检查通过 |
| 2026-12-27 02:39 +08:00 | Codex | Release | [v1.0.94-macos.5](https://github.com/d100000/AI-Helper/releases/tag/v1.0.94-macos.5) | `6756c908` | 正式公开 Apple 芯片版，已确认 Latest，包含中文说明、DMG、应用更新包、清单、签名和校验文件 |
| 2026-12-27 02:39 +08:00 | Codex | 标签 | [v1.0.94-macos.5](https://github.com/d100000/AI-Helper/tree/v1.0.94-macos.5) | `6756c908` | 远端标签与构建提交一致 |
| 2026-12-27 02:38 +08:00 | Codex | Release | `v1.0.94-macos.5` 草稿 | `6756c908` | 上传 5 件附件，说明、提交、文件大小和 SHA-256 均一致 |
| 2026-12-27 02:38 +08:00 | Codex | 发布流程 | `v1.0.94-macos.5` 本机 Apple Silicon | `6756c908` | 从干净提交构建，应用及 DMG 签名与公证均通过，更新清单和应用包验签通过 |
| 2026-12-27 02:33 +08:00 | Codex | push | [feat/group-setup](https://github.com/d100000/AI-Helper/tree/feat/group-setup) | `6756c908` | 已推送会员首页、额度、Mac 自动更新及第 5 版说明。核对远端提交一致，未变更主分支 |
| 2026-12-27 01:03 +08:00 | Codex | 发布流程 | 本机 `v1.0.94-macos.2` | 本地工作区 | 签名、公证、安装包和更新包验证通过，未推送或发布 |
| 2026-12-07 14:34 +07:00 | Codex | 合并推送 | [#4](https://github.com/d100000/AI-Helper/pull/4) → `origin/main` | 功能提交 `b4cdceb1` | 本次合并收录首页改动、审查修复及上传记录，[合并前 CI](https://github.com/d100000/AI-Helper/actions/runs/47771921663) 全部通过 |
| 2026-12-07 14:27 +07:00 | Codex | PR | [#4](https://github.com/d100000/AI-Helper/pull/4) → `main` | `b4cdceb1` | 提交首页保存与测试流程的改动及审查修复 |
| 2026-12-07 14:27 +07:00 | Codex | push | `origin/feat/home-apply-and-test` | `b4cdceb1` | 已上传，核对了全部 20 个文件，本地与远端文件树一致 |
| 2026-12-05 01:38 +07:00 | Codex | 合并 | [#3](https://github.com/d100000/AI-Helper/pull/3) → `main` | `1e10a5fc` | 调研文档已合并，[主分支 CI](https://github.com/d100000/AI-Helper/actions/runs/47399805567) 已通过 |
| 2026-12-05 01:36 +07:00 | Codex | 合并 | [#2](https://github.com/d100000/AI-Helper/pull/2) → `main` | `0685328d` | 共享日志和两款工具的交接入口已进入默认分支 |
| 2026-12-05 01:36 +07:00 | Codex | 合并 | [#1](https://github.com/d100000/AI-Helper/pull/1) → `main` | `808e0780` | Claude 检测修复已进入默认分支；[跨平台 CI](https://github.com/d100000/AI-Helper/actions/runs/47397612029) |
| 2026-12-05 01:35 +07:00 | Codex | PR | [#3](https://github.com/d100000/AI-Helper/pull/3) | `4c160808` | 六份调研文档已上传，合并结果见 PR |
| 2026-12-05 01:35 +07:00 | Codex | push | `origin/codex/configuration-tool-research` | `4c160808` | 成功，与本地 `52362e3e` 的文件树一致 |
| 2026-12-05 01:33 +07:00 | Codex | PR | [#2](https://github.com/d100000/AI-Helper/pull/2) | `e6e6d40a` | 交接文档已提交审阅，基于 #1 的修复 |
| 2026-12-05 01:33 +07:00 | Codex | push | `origin/codex/shared-edit-log` | `e6e6d40a` | 成功，包含 Claude 的日志和 Codex 的交接规则；与本地 `d77e080d` 的文件树一致 |
| 2026-12-05 01:25 +07:00 | Codex | PR | [#1](https://github.com/d100000/AI-Helper/pull/1) → `main` | `ffabab4a` | 已创建，开始跨平台 CI |
| 2026-12-05 01:25 +07:00 | Codex | push | `origin/fix/claude-desktop-detection` | `ffabab4a` | 通过 GitHub 应用上传；与本地 `951ce88b` 的文件树一致 |
| 2026-12-05 01:10 | Claude | push | `origin/main` | `951ce88b` | 未完成：这台电脑没有登录 GitHub，等登录后重试 |
| 2026-12-05 00:10 | Claude | push | `origin/fix/claude-desktop-detection` | `951ce88b` | 失败：原因同上，之后改为合并进 main 再推 |
| 2026-12-01 | 未署名 | push | `origin/fix/macos-update-fallback` | `afe5d71e` | 成功；没有开 PR |
| 2026-11-29 08:28 UTC | 未署名 | push | `origin/main` | `e779caff` | 成功，CI 通过 |
| 2026-11-29 08:18 UTC | 未署名 | 发布流程 | macOS Cloud Release，手动运行两次 | main | 两次都被取消；云端发布到现在没有成功过 |
| 2026-11-29 07:52 UTC | 未署名 | Release | `v1.0.88-macos.7` | `d26701d8` | 已发布，GitHub 标为 latest。附件：DMG、`.app.tar.gz`、`latest.json`、`latest.json.sig`、`SHA256SUMS.txt`。第一个带自动更新的版本 |
| 2026-11-29 06:38 UTC | 未署名 | Release | `v1.0.88-macos.6` | `671560cb` | 已发布。附件：DMG、PKG、`SHA256SUMS.txt`；没有自动更新包 |
| 2026-11-28 08:50 UTC | 未署名 | Release | `v1.0.88-macos.2` | `7ad67719` | 已发布。附件：DMG、PKG、`SHA256SUMS.txt` |
| 2026-11-27 16:02 UTC | 未署名 | Release | `v1.0.88-macos.1` | `3f1ef9d1` | 已发布，没有附件 |
