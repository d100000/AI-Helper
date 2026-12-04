# Configuration managers / provider switchers for AI coding CLIs other than cc-switch (state as of 2026-11-29)

Method note: star counts and feature lists were read from each project's GitHub page / docs on 2026-11-29. GitHub "Releases" panels did not render in the fetches, so most latest-release versions and dates are NOT verified (marked where relevant). Features come from READMEs (self-described), not from hands-on testing.

## Tool inventory: what each tool is, popularity, supported clients, distinctive features

### Takeaway
The field splits into five families: (1) profile/runtime managers that launch the CLI with per-session env or isolated config dirs (CCS, cc-mirror, ccm, ai-claude-start, cc-switch-cli); (2) "zero-config" installers/bootstrappers (zcf); (3) file-writing config managers closest to Bob AI Helper (ccman, CCRelay desktop); (4) local or self-hosted gateways with routing/failover (claude-code-router, ccNexus, Claude Code Hub); (5) single-purpose companions (CCometixLine status line, Codex account switchers). None of the tools reviewed advertises a mandatory real streaming test before saving plus one-click "restore to official" in the way Bob AI Helper does; their distinctive strengths are session isolation, CLI install/update, MCP/skills management, usage/quota display and plan/diff previews.

### Cited Findings

**CCS (kaitranntt/ccs)** — CLI + web dashboard + macOS menu-bar app
- 2.9k stars, 283 forks, 5,030 commits, MIT; described as "Switch between Claude accounts, Gemini, Copilot, OpenRouter (300+ models) via CLIProxyAPI OAuth proxy." Installed with `npm install -g @kaitranntt/ccs`, then `ccs config`; Docker image `ghcr.io/kaitranntt/ccs:latest`; macOS "CCS Bar" via `ccs bar install`. Latest release version not shown. — [GitHub](https://github.com/kaitranntt/ccs)
- Runtimes: Claude Code, Factory Droid (`--target droid`), Codex CLI (`ccs codex`). OAuth providers include Codex, xAI/Grok, Kiro, Claude, Kimi; API/local presets include GLM, Kimi, OpenRouter, Ollama, llama.cpp, Novita, Fireworks, Hugging Face (`ccs api create --preset hf`). — [GitHub](https://github.com/kaitranntt/ccs)
- Dashboard: usage analytics (cost, session patterns), live auth/health monitor, OAuth provider control center; round-robin and fill-first routing; local Anthropic-compatible proxy bridging OpenAI-compatible providers with `profile:model` selectors; managed WebSearch fallback, image analysis and browser automation for third-party launches. — [GitHub](https://github.com/kaitranntt/ccs)
- Docs: multiple accounts run at once in separate terminals, Claude accounts get separate account directories by default with optional shared context groups; dashboard localized in English, Simplified Chinese, Vietnamese, Japanese, Korean, Brazilian Portuguese; runs on macOS, Linux, Windows (PowerShell, CMD, Git Bash); IDE extension setup for VS Code, Cursor, Windsurf; `--thinking` / `--effort` flags across providers. — [CCS docs](https://docs.ccs.kaitran.ca/)
- Docs index lists: "Account Pools" (several Claude accounts as one pool, continues automatically when one hits its limit), "Shared Data" (inspect shared commands, skills, agents), "Settings Workspace" with a backups section, "Updates Center", "Error Codes Reference" (E### IDs with recovery guidance), "CCS Bar" (menu-bar quota, spend, account controls), "Account Safety" (quota monitoring, cross-provider isolation). — [CCS docs index](https://docs.ccs.kaitran.ca/llms.txt)

**zcf (UfoMiao/zcf, "Zero-Config Code Flow")** — npx CLI (plus browser UI in v5)
- 6.1k stars, 419 forks, 604 commits, MIT. The repo's main branch describes ZCF v5, a rewrite not yet published; `npx zcf` still installs v3 (tag `zcf@3.7.3`). — [GitHub](https://github.com/UfoMiao/zcf)
- v5 supported tools: Claude Code, Codex, Antigravity CLI, OpenCode, Cursor CLI, Pi, DeepSeek Harness. One ZCF config holds provider, MCP servers and skills for all tools. — [GitHub](https://github.com/UfoMiao/zcf)
- v5 commands: `npx zcf` (terminal editor), `npx zcf ui` (browser editor), `npx zcf plan` (lists every command and shows a diff of each file it would edit), `npx zcf apply -y` (installs missing tools and writes settings), `npx zcf update` (updates tools using their own updaters). Settings are written with each tool's native commands (`claude mcp add-json`, `npx skills add`). Safety: edits only managed keys, keeps comments and formatting, backs up each file before changing, never prints keys, nothing changes until apply. — [GitHub](https://github.com/UfoMiao/zcf)
- v3 (3.7.3 README): `npx zcf i` runs full init (install, workflows, API/CCR setup, MCP); `npx zcf u` updates workflows only; `--lang zh-CN`; non-interactive provider setup with `-s` (silent), `-p` (provider preset, e.g. `302ai`), `-k` (API key); incorporates CCR, CCometixLine and BMad Method; README in English, Chinese, Japanese. — [zcf 3.7.3 README](https://raw.githubusercontent.com/UfoMiao/zcf/zcf@3.7.3/README.md)

**ccman (2ue/ccman)** — CLI + Electron desktop GUI
- 52 stars, 225 commits, MIT. Manages providers for Codex, Claude Code, Gemini CLI, OpenCode (an `openclaw` command also appears). Commands: `add`, `list`, `use`, `current`, `edit`, `remove`, `clone`, plus MCP, sync, import/export. — [GitHub](https://github.com/2ue/ccman)
- Presets (Anthropic, OpenAI, Gemini, GMN etc.) and custom presets in the desktop app; central MCP management with preset servers (filesystem, GitHub, PostgreSQL, Brave Search, Puppeteer, SQLite, sequential thinking) synced into Claude settings; WebDAV sync with upload/download/smart merge, API keys encrypted with a separate sync password. — [GitHub](https://github.com/2ue/ccman)
- `clean:analyze` reports size of `~/.claude.json`, project and history counts; `clean` offers conservative / moderate / aggressive plans and backs up first. Backups use `.bak` with `600` permissions; sync/import/merge create timestamped backups; normal commands update incrementally and keep user fields. — [GitHub](https://github.com/2ue/ccman)

**cc-mirror (numman-ali/cc-mirror)** — CLI/TUI
- 2.3k stars, 282 forks, MIT. Creates isolated Claude Code variants under `~/.cc-mirror/<variant>/` each with its own `native/` runtime, `config/` (including `.claude.json` for MCP), sessions and credentials; the main Claude Code install is untouched. Each variant gets a launcher command (`zai`, `minimax`, `kimi`, `mirror`) in `~/.local/bin` (macOS/Linux) or `.cmd` + `.mjs` wrappers in `~/.cc-mirror/bin` (Windows). — [GitHub](https://github.com/numman-ali/cc-mirror)
- Providers: Kimi Code, MiniMax, Z.ai, OpenRouter, Vercel AI Gateway, Ollama, NanoGPT, CCRouter, GatewayZ, custom `--base-url`. `quick` (defaults) vs `create` (full wizard) vs bare `npx cc-mirror` (interactive TUI). `doctor` health-checks all variants; `update [name]` refreshes runtime and managed defaults while preserving credentials and custom env keys; runtime channel `stable` / `latest` / pinned version stored in `variant.json`; per-provider brand themes via tweakcc; provider prompt packs; privacy defaults. — [GitHub](https://github.com/numman-ali/cc-mirror)

**claude-code-switch / ccm (foreveryh/claude-code-switch)** — shell scripts
- 670 stars, 91 forks, MIT; v2.4.0 listed in "What's New". `ccm <provider>` switches in the current shell, `ccc <provider>` switches and launches Claude Code. Providers: GLM, DeepSeek, Kimi, Qwen, MiniMax, Seed/Doubao, Claude official, OpenRouter, with global vs China regional endpoints. — [GitHub](https://github.com/foreveryh/claude-code-switch)
- Exports seven variables per provider (`ANTHROPIC_BASE_URL`, `ANTHROPIC_AUTH_TOKEN`, `ANTHROPIC_MODEL`, Opus/Sonnet/Haiku defaults, `CLAUDE_CODE_SUBAGENT_MODEL`). Documents a precedence order: `~/.claude/settings.json` env > project `.claude/settings.local.json` > `~/.ccm_config` > existing env vars. `ccm user` writes user-level settings; `ccm project` creates/removes `.claude/settings.local.json` only for the project. Saves and switches multiple Claude Pro logins (`save-account`, `switch-account`). Install modes: User, System, Project; `--no-rc` skips shell rc changes; `uninstall.sh` provided. — [GitHub](https://github.com/foreveryh/claude-code-switch)

**ai-claude-start (op7418/ai-claude-start)** — npm CLI launcher
- Article dated 2025-10-14: `ai-claude-start setup` wizard; each profile holds API address, key and model; presets for Anthropic, Zhipu, Kimi plus Custom; launching prompts for a profile, and settings are injected temporarily at launch so Claude Code's own settings stay unchanged. — [Tencent Cloud developer article](https://cloud.tencent.com/developer/news/3101036)

**cc-switch-cli (SaladDay/cc-switch-cli)** — Rust CLI/TUI fork of cc-switch (included because it adds features beyond the GUI)
- 5.6k stars, 389 forks, version badge 5.11.4. Apps: Claude Code, Codex, Gemini, OpenCode, Hermes, OpenClaw, Pi. `cc-switch start claude <id>` runs a session with a given provider without changing the global provider (`--dry-run` previews); `provider stream-check <id>`, speed tests and model discovery; `env check` finds conflicting environment variables; 30-day usage view and `sessions sync-usage`; MCP, prompts, skills with skills.sh marketplace search; named backups with auto-rotation (keeps 10); WebDAV sync compatible with upstream; per-app proxy daemon (macOS/Linux, foreground on Windows); `cc-switch update` with specific-version option. — [GitHub](https://github.com/saladday/cc-switch-cli)

**Claude Code Router (musistudio/claude-code-router)** — gateway + CLI + desktop app
- 38.4k stars, 3.2k forks; release links show v3.1.6. `ccr ui` opens a management UI at `127.0.0.1:3458`, gateway on `:3456`; desktop app for macOS/Windows/Linux with Providers, Server, Agent Config, Routing, Logs; agents supported include Claude Code, Codex, Grok CLI, Kimi CLI, OpenCode, Pi. — [GitHub](https://github.com/musistudio/claude-code-router)
- Routing by header/body conditions with rewrites, retries, ordered fallbacks; credential pools and key rotation; separate client keys with expiration and local request/token/image limits; request logs with resolved provider, model, latency, tokens, estimated cost; "fusion" vision / web search / MCP tools add-ons for models that lack them. — [GitHub](https://github.com/musistudio/claude-code-router)

**ccNexus (lich0821/ccNexus)** — Go + Wails v2 desktop gateway
- 964 stars, 131 forks, MIT; Windows/macOS/Linux desktop builds, headless server mode, Docker. Gateway for Claude Code and Codex CLI: multi-endpoint rotation with automatic failover, protocol conversion among Claude / OpenAI Chat / OpenAI Responses / Gemini, per-endpoint model override. — [GitHub](https://github.com/lich0821/ccNexus)
- Codex token pool (batch import, rotation, refresh after 401, failed-token isolation, status such as expiring / invalid); usage stats for today / yesterday / week / month per credential; `/v1/models` with cache; endpoint filtering and one-click clone; WebDAV sync. — [GitHub](https://github.com/lich0821/ccNexus)

**Claude Code Hub (ding113/claude-code-hub)** — self-hosted team proxy (Next.js, Hono, PostgreSQL, Redis)
- 3.4k stars, 392 forks, MIT; README says a successor "CC Hub Plus" (AGPL) is planned and the project is mid-refactor. Provider selection by weight, priority and group; circuit breaker (resets after 30 minutes); up to 3 failover retries; Redis session stickiness (5 min default); limits by RPM, 5-hour / weekly / monthly spend and concurrent sessions; dashboard, request logs, per-user leaderboard, LiteLLM price sync; one-click `deploy.sh` / `deploy.ps1` that installs Docker and generates secrets. — [GitHub](https://github.com/ding113/claude-code-hub)

**CCometixLine (Haleclipse/CCometixLine)** — Rust status line for Claude Code
- About 3.6k stars, 227 forks, MIT; prebuilt for Linux x64/arm64, macOS Intel/Apple Silicon, Windows x64; `npm install -g @cometix/ccline`. First run is a walkthrough (font check, preset selection, configure Claude Code) that shows the `settings.json` change before writing and keeps a backup. — [GitHub](https://github.com/Haleclipse/CCometixLine)
- 30+ metrics (model, context, 5-hour and weekly quota with pace, cost, cache countdown/hit ratio, git); full-screen configurator with live preview, undo/redo; 8 presets, 13 palettes; a `models.toml` corrects model names and context windows for third-party models because Claude Code assumes a 200k window for unknown models. The v2 rewrite removed the earlier Claude Code patcher. — [GitHub](https://github.com/Haleclipse/CCometixLine)

**CCRelay (inflaborg/ccrelay)** — desktop app (macOS/Windows) + VS Code extension
- 30 stars, MIT. Switches Claude Code, Claude Desktop and ChatGPT/Codex to third-party models; local proxy on `127.0.0.1:7575` converting Anthropic Messages / OpenAI Chat Completions / OpenAI Responses; config changes apply without restart for Claude Code (next request), Codex and ChatGPT app need a restart; wildcard `modelMap` and separate `vlModelMap` for vision requests; log viewer with zip export; dashboard with token usage, cache hit rate, time to first token, output speed; a Chat tab to test providers; in VS Code one window is Leader (runs the server) and others Followers, with automatic takeover. — [GitHub](https://github.com/inflaborg/ccrelay)

**ccswitch VS Code extension (bluenoah1991/ccswitch, seen via fork gradient30/ccswitch)**
- VS Code extension for switching Claude Code API providers (Zhipu, MiniMax, Kimi, Synthetic, other Anthropic-compatible); environment variables are configured automatically with no manual file editing. The fork has 0 stars; feature detail is thin. — [GitHub fork](https://github.com/gradient30/ccswitch)
- Other IDE-side switchers surfaced by search but not opened: "Claude Code Personae" (Anthropic Direct / AWS Bedrock / local models), "CCAS" Cursor extension. — [Claude Code Personae](https://easytocloud.github.io/bedrock-claude-code); [Cursor forum CCAS post](https://forum.cursor.com/t/ccas-a-cursor-extension-helps-you-quickly-switch-claude-code-api-providers-without-leaving-cursor/145891.md)

**Codex account/config managers**
- Codex Switcher (Lampese/codex-switcher): 943 stars, Tauri + Rust desktop app for macOS/Windows/Linux; multi-account switching from window, tray menu or tray popup; 5-hour and weekly rate-limit windows, reset timing, credits, subscription expiry; warm-up (manual, after each reset window, or scheduled); detects running Codex sessions before a switch and offers force-close; optional conversation recovery after quota stops or switches; ChatGPT OAuth or `auth.json` import; LAN browser dashboard. — [GitHub](https://github.com/Lampese/codex-switcher)
- codexctl (Sawmills/codexctl): 15 stars, Rust; `codexctl use` switches the active auth file; `codexctl codex --account NAME` pins a session to an account and `exec --account` runs a child with its own isolated Codex home; `status` / `list` / `whoami` / `resets` with JSON output and a statusline option. — [GitHub](https://github.com/Sawmills/codexctl)
- Other Codex switchers surfaced by search only (not opened): codex-switch (PyPI, keeps named copies in `~/.codex-switch/` and swaps `auth.json`), codex-profiles, codex-auth-switcher (`cx`), codex-multi-auth. — [codex-switch on PyPI](https://pypi.org/project/codex-switch/); [codex-profiles](https://docs.rs/crate/codex-profiles/0.3.0); [codex-auth-switcher](https://yazelin.github.io/codex-auth-switcher/en/)

**Other launchers surfaced by search (not opened, unverified)**
- "CC Launcher" (Gitee minimote/cc-launcher) starts Claude Code with a chosen CC-Switch provider and can run several instances with different providers. — [Gitee](https://gitee.com/minimote/cc-launcher)
- "cc_start" was reported in May 2026 as a launcher/config manager with CLI and desktop forms that calls different models without modifying config files. — [80aj.com](https://www.80aj.com/2026/05/26/cc-start-model-switcher/)

### Inferences
- Bob AI Helper's closest functional peers (write into client config files, GUI, multi-client) are ccman and CCRelay, both small (52 and 30 stars). The popular non-cc-switch tools (CCR 38.4k, zcf 6.1k, cc-switch-cli 5.6k, CCometixLine 3.6k, Claude Code Hub 3.4k, CCS 2.9k, cc-mirror 2.3k) win on something other than file writing: routing, bootstrapping, isolation, or status/usage visibility.
- zcf v5 lists DeepSeek Harness as a target, so it is the only reviewed tool that overlaps Bob AI Helper on that client.
- cc-switch-cli's `env check` and CCometixLine's `models.toml` correspond to things the Bob AI Helper working tree already appears to be adding (`env_conflicts.rs`, `model_limits.rs`), which suggests these are recognised pain points.

### Gaps
- Latest release versions/dates for CCS, zcf (other than the 3.7.3 tag), ccman, cc-mirror, ccNexus, Claude Code Hub, CCometixLine, CCRelay, Codex Switcher, codexctl were not visible in fetched pages.
- "Claude Code Config GUI" as a specific named product was not identified; vibe-kanban-style launchers with provider profiles were not researched (ran out of budget).
- Chinese community sentiment (linux.do, V2EX, Juejin, Bilibili) and Reddit/HN threads were not sampled; all findings are from project pages plus one Tencent Cloud article.
- ai-claude-start's star count, current maintenance state and key storage method are unknown (source is a 2025-10 article).

## How do they handle multiple profiles/accounts, per-project config, and concurrent sessions with different providers?

### Takeaway
The dominant pattern outside file-writing tools is "do not touch the global config": inject env at launch or give each profile its own config directory and wrapper command, which makes concurrent sessions with different providers trivial. File-writing tools switch one global active provider, and gateways move switching into a local proxy so the client config never changes.

### Cited Findings
- CCS: several accounts run at once in separate terminals; Claude accounts get separate account directories by default with optional shared context groups; profile switching (`ccs`, `ccs glm`, `ccs codex`) does not rewrite config files. — [CCS docs](https://docs.ccs.kaitran.ca/); [GitHub](https://github.com/kaitranntt/ccs)
- CCS "Account Pools" run several Claude accounts as one pool and continue automatically when one hits its limit. — [CCS docs index](https://docs.ccs.kaitran.ca/llms.txt)
- cc-mirror: each variant has its own config, sessions, MCP servers, credentials and a dedicated launcher command; the main install is untouched. — [GitHub](https://github.com/numman-ali/cc-mirror)
- ccm: per-shell switching (`ccm`), switch-and-launch (`ccc`), user-level write (`ccm user`) and project-only override via `.claude/settings.local.json` (`ccm project`); multiple Claude Pro logins saved and switched. — [GitHub](https://github.com/foreveryh/claude-code-switch)
- ai-claude-start: profile chosen at each launch, settings injected temporarily. — [Tencent Cloud developer article](https://cloud.tencent.com/developer/news/3101036)
- cc-switch-cli: `start claude <id>` / `start codex <id>` launches with a provider without changing the global one, with `--dry-run`. — [GitHub](https://github.com/saladday/cc-switch-cli)
- codexctl: `codex --account NAME` pins a session; `exec --account` uses an isolated Codex home. — [GitHub](https://github.com/Sawmills/codexctl)
- Codex Switcher: detects running Codex sessions before switching and offers force-close; optional conversation recovery after a switch. — [GitHub](https://github.com/Lampese/codex-switcher)
- CCRelay: switch takes effect on Claude Code's next request without restart; Codex/ChatGPT app need restart; VS Code multi-window Leader/Follower sync. — [GitHub](https://github.com/inflaborg/ccrelay)
- CCR / ccNexus / Claude Code Hub: switching, rotation and failover happen in the gateway (ordered fallbacks, credential pools, endpoint rotation, weight/priority scheduling). — [CCR](https://github.com/musistudio/claude-code-router); [ccNexus](https://github.com/lich0821/ccNexus); [Claude Code Hub](https://github.com/ding113/claude-code-hub)
- ccman: one active provider per tool via `use`, with `clone` to duplicate a provider entry. — [GitHub](https://github.com/2ue/ccman)

### Inferences
- A file-writing app can add concurrency cheaply by offering "open a terminal with this provider just for this session" (env injection or a per-profile `CLAUDE_CONFIG_DIR` / `CODEX_HOME`) alongside the global write; several tools treat that as the headline feature.
- Per-project override (writing `.claude/settings.local.json` in a chosen folder) is a small step from global writing and is offered by only one reviewed tool (ccm).
- Warning the user that a client is running, and stating whether a restart is needed for the change to take effect per client, is an explicit UX feature in Codex Switcher and CCRelay.

### Gaps
- The exact isolation mechanism in CCS (env var vs directory layout, what is symlinked) was not confirmed from primary text.
- No evidence gathered on how any tool handles per-project config for Codex.

## Do they install the CLIs themselves, diagnose environment problems ("doctor"), fix PATH/shell issues?

### Takeaway
Installing/updating the CLIs is zcf's core proposition and cc-mirror manages its own pinned runtimes; an explicit `doctor` command was confirmed only for cc-mirror, with CCS offering error codes and a health monitor and cc-switch-cli an env-conflict check. No reviewed tool was confirmed to repair PATH automatically.

### Cited Findings
- zcf v5: `npx zcf apply -y` installs missing tools and writes their settings; `npx zcf update` updates tools via their own updaters; v3 `npx zcf i` covers install + workflows + API/CCR + MCP. — [GitHub](https://github.com/UfoMiao/zcf); [zcf 3.7.3 README](https://raw.githubusercontent.com/UfoMiao/zcf/zcf@3.7.3/README.md)
- cc-mirror: `doctor` health-checks all variants; `update` refreshes the native runtime; runtime channel `stable` / `latest` / pinned; on Windows the user adds `~/.cc-mirror/bin` to PATH or runs the `.cmd` directly. — [GitHub](https://github.com/numman-ali/cc-mirror)
- CCS: docs list Troubleshooting, an Error Codes Reference (E### IDs with recovery guidance), a Live Auth Monitor and an "Updates Center" inbox with support matrix. — [CCS docs index](https://docs.ccs.kaitran.ca/llms.txt)
- cc-switch-cli: `env check` detects variables that override provider settings; `provider stream-check`, speed tests, model discovery; `cc-switch update` self-update. — [GitHub](https://github.com/saladday/cc-switch-cli)
- ccm: installer edits `~/.zshrc` / `~/.bashrc` (optional via `--no-rc`) and documents settings precedence so users can see why a switch did not take effect. — [GitHub](https://github.com/foreveryh/claude-code-switch)
- CCometixLine: first-run walkthrough includes a font check; requires Claude Code 2.1.153+ and states version requirements per metric. — [GitHub](https://github.com/Haleclipse/CCometixLine)
- Claude Code Hub: deploy script installs Docker if needed and generates tokens/passwords. — [GitHub](https://github.com/ding113/claude-code-hub)

### Inferences
- For non-technical users, the unmet need is the step before configuration: "is Claude Code / Codex installed, is Node present, is the version new enough". zcf addresses this from the terminal; a GUI doing the same (detect, one-click install/upgrade, show version and minimum-version warnings) is not offered by the GUI tools reviewed.
- A GUI "doctor" page could combine what these tools scatter across commands: CLI presence/version, conflicting env vars, settings-precedence explanation, endpoint stream check, and error codes with recovery steps.

### Gaps
- Whether CCS has a `ccs doctor` command in the current version was not confirmed (docs index does not list one).
- zcf's handling of Node/npm detection, Windows/WSL/Termux specifics and uninstall was not visible in the pages fetched.
- No tool was found that documents automatic PATH repair.

## Do they manage MCP servers, skills, prompts, status lines, hooks, output styles?

### Takeaway
MCP management with preset servers is common (zcf, ccman, cc-switch-cli, cc-mirror); skills are handled by zcf v5, cc-switch-cli and CCS; status line is delegated to CCometixLine (bundled by zcf v3). Hooks and output-style management were not confirmed in any fetched page.

### Cited Findings
- zcf v5 keeps provider, MCP servers and skills in one config and applies them with native commands (`claude mcp add-json`, `npx skills add`); v3 bundles workflows, CCR and CCometixLine. — [GitHub](https://github.com/UfoMiao/zcf); [zcf 3.7.3 README](https://raw.githubusercontent.com/UfoMiao/zcf/zcf@3.7.3/README.md)
- ccman: central MCP list with preset servers synced to Claude settings (Codex not supported for MCP); desktop app lets users choose whether MCP syncs to Claude or Gemini. — [GitHub](https://github.com/2ue/ccman)
- cc-switch-cli: MCP, prompts and skills across apps, skill repos and skills.sh marketplace search. — [GitHub](https://github.com/saladday/cc-switch-cli)
- cc-mirror: provider-managed MCP servers updated on `update` while user-added servers are kept; provider prompt packs; themes via tweakcc. — [GitHub](https://github.com/numman-ali/cc-mirror)
- CCS: dashboard "Shared Data" for shared commands, skills, agents; managed WebSearch fallback, image analysis and browser automation for third-party providers. — [CCS docs index](https://docs.ccs.kaitran.ca/llms.txt); [GitHub](https://github.com/kaitranntt/ccs)
- CCR: adds vision, web search and MCP tools to models lacking them ("fusion"). — [GitHub](https://github.com/musistudio/claude-code-router)
- CCometixLine: status line with quota pace, cost, cache metrics, subagent status line, and `models.toml` to fix context-window assumptions for third-party models. — [GitHub](https://github.com/Haleclipse/CCometixLine)

### Inferences
- When Claude Code is pointed at a non-Anthropic endpoint, built-in WebSearch and image understanding often stop working; CCS and CCR treat "restore missing capabilities" as a feature. A relay-focused app could offer a one-click MCP preset for web search/vision as the equivalent.
- A one-click "install a recommended status line showing balance/usage" is a visible, beginner-friendly add-on that pairs naturally with an account-balance feature.

### Gaps
- No primary evidence gathered about hooks or output-style management in any tool (zcf v3 is widely described as shipping output styles, but the fetched README did not show it — unverified).

## Onboarding UX for beginners: wizards, presets, templates

### Takeaway
Onboarding relies on provider presets plus a two-tier flow (quick defaults vs full wizard), with previews before writing; several tools localize into multiple languages and ship regional (China/global) endpoint variants.

### Cited Findings
- cc-mirror: `quick` (defaults and flags) vs `create` (full wizard) vs interactive TUI. — [GitHub](https://github.com/numman-ali/cc-mirror)
- zcf: `npx zcf` interactive menu, `zcf ui` browser editor, `zcf plan` preview of commands and file diffs; silent mode with provider preset and key flags (`-s -p 302ai -k`). — [GitHub](https://github.com/UfoMiao/zcf); [zcf 3.7.3 README](https://raw.githubusercontent.com/UfoMiao/zcf/zcf@3.7.3/README.md)
- ai-claude-start: `setup` wizard with Anthropic / Zhipu / Kimi presets and Custom. — [Tencent Cloud developer article](https://cloud.tencent.com/developer/news/3101036)
- ccm: presets with global vs China endpoints per provider; `ccm update-config` refreshes model IDs. — [GitHub](https://github.com/foreveryh/claude-code-switch)
- ccman: built-in and custom presets; quick commands that apply a known-good configuration in one step. — [GitHub](https://github.com/2ue/ccman)
- CCometixLine: first-run walkthrough that shows the `settings.json` change before writing; live-preview configurator with undo/redo and saved presets. — [GitHub](https://github.com/Haleclipse/CCometixLine)
- CCS: dashboard in six languages; `ccs api create --preset`. — [CCS docs](https://docs.ccs.kaitran.ca/); [GitHub](https://github.com/kaitranntt/ccs)
- CCRelay: built-in Chat tab to test a provider. — [GitHub](https://github.com/inflaborg/ccrelay)

### Inferences
- "Show exactly what will change before writing" (zcf plan, CCometixLine, cc-switch-cli `--dry-run`) is a recurring trust feature; for non-technical users a plain-language version ("we will change 2 settings in Claude Code; you can undo this") would be the equivalent.
- A chat box to send one test message after configuring is a friendlier confirmation of success than a log of a streaming test.

### Gaps
- No usability evidence (user reports) on which onboarding flows actually work for beginners.

## Any safety features (backup, rollback, key encryption)?

### Takeaway
Backups before write are common; managed-key-only edits and preview are the stronger practices (zcf v5). Key encryption at rest in an OS store was not confirmed for any reviewed tool; encryption shows up only for WebDAV sync (ccman).

### Cited Findings
- zcf v5: edits only managed keys, keeps comments/formatting, backs up each file before changing, never prints keys, nothing changes until apply. — [GitHub](https://github.com/UfoMiao/zcf)
- ccman: `.bak` backups with `600` permissions, timestamped backups on sync/import/merge, incremental updates preserving user fields; WebDAV sync encrypts API keys with a separate sync password; note its quick commands overwrite tool configs. — [GitHub](https://github.com/2ue/ccman)
- cc-switch-cli: named backups with auto-rotation (keeps 10), import/export. — [GitHub](https://github.com/saladday/cc-switch-cli)
- cc-mirror: never touches the main install; update preserves credentials and custom env keys. — [GitHub](https://github.com/numman-ali/cc-mirror)
- CCS: Settings Workspace has a backups section; "Account Safety" covers quota monitoring and cross-provider isolation. — [CCS docs index](https://docs.ccs.kaitran.ca/llms.txt)
- CCometixLine: keeps a backup of `settings.json` and shows the change first. — [GitHub](https://github.com/Haleclipse/CCometixLine)
- CCR: separate client keys with expiry and local request/token limits; Claude Code Hub: spend caps and concurrency limits per key/user. — [CCR](https://github.com/musistudio/claude-code-router); [Claude Code Hub](https://github.com/ding113/claude-code-hub)
- ccNexus headless mode has optional Basic Auth and recommends trusted networks or TLS reverse proxy. — [GitHub](https://github.com/lich0821/ccNexus)

### Inferences
- Bob AI Helper's OS-keystore secret storage, credential host policy and snapshot-based "restore to official" appear stronger than what these tools document; the borrowable items are user-visible ones: a browsable backup history with named restore points, and a pre-write diff.

### Gaps
- Whether any of these tools store keys in Keychain/DPAPI/Secret Service was not found in fetched pages (codexctl "optional encryption" was claimed in a search summary but not present on its repo page — unverified).

## Deduplicated list of distinctive feature ideas across all tools

### Takeaway
The ideas most applicable to a beginner-oriented file-writing GUI are: session-scoped launch, CLI install/update with a doctor page, a pre-write preview, running-client detection, usage/quota visibility, MCP/skills presets that restore missing capabilities, and backup history.

### Cited Findings
1. Session-scoped launch without changing global config; run different providers side by side — [cc-switch-cli](https://github.com/saladday/cc-switch-cli); [ai-claude-start article](https://cloud.tencent.com/developer/news/3101036); [CCS docs](https://docs.ccs.kaitran.ca/)
2. Fully isolated per-provider variants with their own launcher command and config dir — [cc-mirror](https://github.com/numman-ali/cc-mirror)
3. Per-project override written to `.claude/settings.local.json` — [ccm](https://github.com/foreveryh/claude-code-switch)
4. Install missing CLIs and update them through their own updaters; pin runtime channel/version — [zcf](https://github.com/UfoMiao/zcf); [cc-mirror](https://github.com/numman-ali/cc-mirror)
5. `doctor` health check; error codes with recovery guidance; env-variable conflict check; documented settings precedence — [cc-mirror](https://github.com/numman-ali/cc-mirror); [CCS docs index](https://docs.ccs.kaitran.ca/llms.txt); [cc-switch-cli](https://github.com/saladday/cc-switch-cli); [ccm](https://github.com/foreveryh/claude-code-switch)
6. Plan/diff or dry-run preview before any write — [zcf](https://github.com/UfoMiao/zcf); [CCometixLine](https://github.com/Haleclipse/CCometixLine); [cc-switch-cli](https://github.com/saladday/cc-switch-cli)
7. Detect running client sessions before switching, offer force-close, state whether restart is needed, recover interrupted conversations — [Codex Switcher](https://github.com/Lampese/codex-switcher); [CCRelay](https://github.com/inflaborg/ccrelay)
8. Tray / menu-bar quick switch with quota and spend display — [Codex Switcher](https://github.com/Lampese/codex-switcher); [CCS docs index](https://docs.ccs.kaitran.ca/llms.txt)
9. Usage and cost statistics from local session data; request logs with latency, tokens, cost, time to first token; log export as zip for support — [cc-switch-cli](https://github.com/saladday/cc-switch-cli); [CCR](https://github.com/musistudio/claude-code-router); [CCRelay](https://github.com/inflaborg/ccrelay)
10. Account pools / automatic failover when a limit is hit; endpoint rotation; circuit breaker — [CCS docs index](https://docs.ccs.kaitran.ca/llms.txt); [ccNexus](https://github.com/lich0821/ccNexus); [Claude Code Hub](https://github.com/ding113/claude-code-hub)
11. Scheduled quota warm-up after each reset window — [Codex Switcher](https://github.com/Lampese/codex-switcher)
12. MCP preset catalog synced to clients; skills marketplace search; shared commands/skills/agents across profiles — [ccman](https://github.com/2ue/ccman); [cc-switch-cli](https://github.com/saladday/cc-switch-cli); [CCS docs index](https://docs.ccs.kaitran.ca/llms.txt)
13. Restore capabilities missing on third-party models (web search, vision, browser automation) — [CCS](https://github.com/kaitranntt/ccs); [CCR](https://github.com/musistudio/claude-code-router)
14. Separate vision-model mapping and wildcard model maps — [CCRelay](https://github.com/inflaborg/ccrelay)
15. Status line setup with quota pace, cost, cache metrics; correct context-window sizes for third-party models — [CCometixLine](https://github.com/Haleclipse/CCometixLine)
16. Quick vs full wizard; provider presets with China/global endpoints; refreshable model IDs; silent preset+key CLI flags — [cc-mirror](https://github.com/numman-ali/cc-mirror); [ccm](https://github.com/foreveryh/claude-code-switch); [zcf 3.7.3 README](https://raw.githubusercontent.com/UfoMiao/zcf/zcf@3.7.3/README.md)
17. In-app chat tab to test a provider — [CCRelay](https://github.com/inflaborg/ccrelay)
18. `~/.claude.json` analysis and cleanup with tiered plans and backup — [ccman](https://github.com/2ue/ccman)
19. WebDAV multi-device sync with keys encrypted by a separate password; import/export; clone a provider entry — [ccman](https://github.com/2ue/ccman); [ccNexus](https://github.com/lich0821/ccNexus)
20. Named backups with rotation and a visible backups section — [cc-switch-cli](https://github.com/saladday/cc-switch-cli); [CCS docs index](https://docs.ccs.kaitran.ca/llms.txt)
21. Per-provider brand themes and prompt packs for the client — [cc-mirror](https://github.com/numman-ali/cc-mirror)
22. Multi-language UI (six languages in CCS dashboard) — [CCS docs](https://docs.ccs.kaitran.ca/)
23. Local client keys with expiry and usage limits for sharing a gateway — [CCR](https://github.com/musistudio/claude-code-router)
24. VS Code-side switching with multi-window Leader/Follower sync — [CCRelay](https://github.com/inflaborg/ccrelay)

### Inferences
- Highest fit for a non-technical audience (low concept load, visible benefit): items 4, 5, 6 (in plain language), 7, 8, 9 (usage only), 13, 17, 20.
- Items 10, 14, 23 require a general local proxy; Bob AI Helper already hosts bridges for Cursor and Accio Work, so these are extensions of existing infrastructure rather than new architecture, but they add concepts the home page currently avoids.
- Items 1-3 would be a different operating mode from "write the global config" and would need a launch-terminal step; they matter mainly to users who mix an official subscription with a relay.

### Gaps
- No ranking by user demand is possible from the sources gathered; popularity of the host tool is the only proxy.
