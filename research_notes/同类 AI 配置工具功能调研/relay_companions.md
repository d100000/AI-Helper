# Relay / vendor companion tools and onboarding flows for AI coding clients (state as of 2026-11-29)

Research note on method and confidence: about 16 search/fetch calls. Primary pages actually fetched and read: Z.ai coding-tool-helper docs, MiniMax `mmx-cli agent setup` docs, New API "CC Switch" docs page, cc-switch GitHub README, OpenRouter Claude Code integration guide. Everything else comes from search-result summaries (often third-party CSDN / Juejin / blog posts) and is marked "unverified" below. The official sites of PackyCode, 88code, AnyRouter, AICodeMirror, yescode and Right Code were NOT reached directly (search returned no official doc pages for them); statements about them are second-hand.

## Q0. Inventory: how does each service onboard users to coding clients?

### Takeaway
Three patterns dominate: (a) model vendors with coding plans ship an `npx` interactive wizard (Zhipu `@z_ai/coding-helper`, MiniMax `mmx-cli agent setup`) that detects/installs the client and writes its config; (b) relay stations built on new-api / sub2api mostly rely on docs + shell one-liners + a `ccswitch://` deep link into the third-party CC Switch desktop app rather than building their own desktop helper; (c) international aggregators (OpenRouter) stay docs-only with env vars and `/status` verification. A first-party, logged-in desktop companion like Bob AI Helper is rare among the services found; no other relay's own desktop app with account login was confirmed.

### Cited Findings
| Service | Onboarding form | Evidence quality |
|---|---|---|
| Zhipu / Z.ai GLM Coding Plan | `npx @z_ai/coding-helper` (also `coding-helper` / `chelper` global) interactive wizard | fetched official docs |
| MiniMax (M Plan / Token Plan) | `npx -y mmx-cli@latest agent setup` wizard + non-interactive flags | fetched official docs |
| new-api based relays (generic) | Token page dropdown -> `ccswitch://` deep link into CC Switch; also per-client docs (Cherry Studio, AQBot `aqbot://`, etc.) | fetched official docs |
| CC Switch (third-party desktop app that most relays piggyback on) | Tauri desktop app, 90+ provider presets, deep-link import, sponsor listings of relays | fetched README |
| OpenRouter | Docs only: env vars in shell profile, `/status` verify, optional statusline script | fetched official docs |
| Kimi Code (Moonshot) | Docs only: env vars for Claude Code, verify with `/status` | search summary of official help page |
| DuckCoding | Mirror "download center" with `curl ... | bash` and PowerShell `irm ... | iex` one-liners that install Claude Code | search summary of official mirror page |
| AICodeMirror | Docs + own config script (env check script, uninstall old version, install official npm package, run config script); Windows env vars | third-party tutorials only, unverified |
| AnyRouter | Docs: `npm i -g @anthropic-ai/claude-code`, then env vars in `~/.zshrc`/`~/.bashrc`; sign-up credit + invite bonus | third-party blogs only, unverified |
| 88code | An npm package `88-auto-config` (`88config`) with interactive menu exists; whether official is unverified | package stats page, unverified |
| PackyCode | Listed as CC Switch sponsor with a built-in preset and promo code; own script/helper not found | CC Switch README |
| Right Code | Listed as CC Switch sponsor (preset); own helper not found | CC Switch README |
| yescode | Nothing found | gap |
| Volcengine Ark Coding Plan, Alibaba Bailian Coding Plan | Console -> create API key -> paste into tool; no official npx/desktop helper found | third-party tutorials, unverified |
| SiliconFlow | Publishes an official "use SiliconCloud in CC Switch" doc page (i.e. points users to CC Switch) | search result title only |
| DeepSeek | No helper found in this research; CC Switch has a built-in DeepSeek balance query | CC Switch README |

- Zhipu's helper supports Claude Code, Codex, OpenCode, Crush, Factory Droid; wizard steps: UI language, plan (China / international), API key, tools to manage, auto-install missing tools, load plan into tool, optional MCP management — [Z.ai docs](https://docs.z.ai/devpack/extension/coding-tool-helper.md)
- MiniMax's wizard supports Claude Code, Codex CLI, OpenCode, Grok CLI, Hermes Agent, Pi — [MiniMax docs](https://platform.minimax.io/docs/token-plan/agent-setup.md)
- New API: add `{ "CC Switch": "ccswitch" }` under System Settings -> Chat Settings; then each token's dropdown shows "CC Switch", which opens a dialog (Application: Claude / Codex / Gemini; Name; Main Model required; Haiku / Sonnet / Opus models optional) and then launches CC Switch — [New API docs](https://docs.newapi.ai/en/docs/apps/cc-switch)
- New API docs sidebar lists other client guides: Cherry Studio ("one-click API key entry"), AQBot (`aqbot://` one-click import), AionUi, DeepChat, FluentRead, OpenClaw, LangBot, AstrBot, Claude Code, Codex CLI, Factory Droid CLI — [New API docs](https://docs.newapi.ai/en/docs/apps/cc-switch)
- CC Switch README lists ~37 sponsor/partner relays (AICodeMirror, PackyCode, Right Code, 88API, SiliconFlow, new-api, etc.), each with a referral link / promo blurb; presets are searchable by Chinese name and domain — [cc-switch README](https://github.com/farion1231/cc-switch)
- PackyCode blurb in cc-switch: register via the project's link and enter promo code "cc-switch" at recharge for 10% off — [cc-switch fork README](https://github.com/hidoos/cc-switch)
- DuckCoding mirror download page offers Claude Code install one-liners for macOS/Linux (curl + bash) and Windows PowerShell (`irm <mirror>/install.ps1 | iex`) — [DuckCoding mirror](https://mirror.duckcoding.com/downloads.html)
- `88-auto-config` npm package: interactive menu, environment detection, connection test, automatic `.bak` backups; commands `88config` / `88code-auto-config` — [pkgstats](https://www.pkgstats.com/pkg:88-auto-config) (third-party publisher; official status unverified)
- Kimi Code: benefit usable in Claude Code, Roo Code, OpenCode; create API key in Kimi Code console, skip default login, set env vars, confirm with `/status`; no one-click tool mentioned — [Kimi help](https://www.kimi.com/zh-cn/help/kimi-code/third-party-agents)
- sub2api: official domains are only sub2api.org and pincc.ai; community users deploy it and then use CC Switch (or hand-edit Codex auth file) on the client side — [NodeSeek thread](https://www.nodeseek.com/post-820217-1), [sub2api fork README](https://github.com/kituin/sub2api)
- Volcengine Ark / Bailian coding plans: purchase -> create API key -> copy into tool; tutorials suggest CC Switch for switching — [runoob Ark](https://www.runoob.com/claude-code/volcengine-coding-plan.html), [runoob Coding Plan](https://www.runoob.com/claude-code/coding-plan.html)

### Inferences
- CC Switch has become the de-facto "client side" of the relay ecosystem; relays compete for its preset/sponsor slots instead of writing their own helper. A relay-owned helper differentiates by doing what CC Switch cannot: account login, token/group selection, balance, real streaming test, non-technical UX.
- Being importable from the web console (deep link from the token page) is now table stakes for new-api based stations.

### Gaps
- Official docs of PackyCode, 88code, AnyRouter, AICodeMirror, yescode, Right Code were not reached; whether any of them ships an official desktop client or script is unconfirmed.
- No official helper found for Volcengine Ark, Bailian/Qwen, DeepSeek, SiliconFlow; absence is from search only, not from reading their docs.
- sub2api's own user console features (e.g. "use key" dialog with generated config snippets or CC Switch import) were not verified from the official repo.

## Q1. Do helpers install the client itself, handle Windows/WSL/PATH problems, and verify the result?

### Takeaway
Yes for vendor wizards: both Zhipu and MiniMax detect the tool on PATH, offer to install it with the official installer, and have a verification step (`doctor`; key verification + per-tool check before writing). Relay stations mostly offer install one-liners/mirrors and leave verification to `/status`.

### Cited Findings
- Zhipu helper: "Automatically detect, install, and configure coding tools"; `coding-helper doctor` checks system configuration and tool status and is the recommended first troubleshooting step; `auth revoke` removes the stored key; `auth reload claude` reloads the plan into Claude Code; requires Node.js >= 18 — [Z.ai docs](https://docs.z.ai/devpack/extension/coding-tool-helper.md)
- MiniMax wizard: if a tool is not on PATH it offers to install; verifies the API key, shows the official installer command before running it, checks each installed tool before writing config; if install fails the user can skip and still write config; auto-install supports macOS/Linux/Windows — [MiniMax docs](https://platform.minimax.io/docs/token-plan/agent-setup.md)
- MiniMax wizard safety: updates only MiniMax settings, keeps other providers, creates timestamped `.bak` before changing an existing file, restricts file permissions to current user (not on Windows), restores changed files if any step fails; `--dry-run` previews changes; `--output json` for automation; stops without changing anything if Codex `model_catalog_json` points to a custom file — [MiniMax docs](https://platform.minimax.io/docs/token-plan/agent-setup.md)
- MiniMax wizard asks which key type the user has (plan key `sk-cp-...` vs pay-as-you-go `sk-api-...`) and which region, because they are billed separately — [MiniMax docs](https://platform.minimax.io/docs/token-plan/agent-setup.md)
- MiniMax troubleshooting lists env vars overriding config (`ANTHROPIC_AUTH_TOKEN`, `ANTHROPIC_BASE_URL`, `OPENAI_API_KEY`, `OPENAI_BASE_URL`) as a cause of "tool still reaches another service"; the docs tell users to check manually (wizard detection not stated) — [MiniMax docs](https://platform.minimax.io/docs/token-plan/agent-setup.md)
- OpenRouter: verification is `/status` (should show auth token source and base URL) plus seeing requests in the Activity dashboard; a prior Anthropic login must be cleared with `/logout` (cached session lives in macOS Keychain); a real `ANTHROPIC_API_KEY` in the shell causes direct-Anthropic auth; base URL must not end with `/v1` (404) — [OpenRouter guide](https://openrouter.ai/docs/cookbook/coding-agents/claude-code-integration.md)
- DuckCoding hosts mirrored install scripts for Claude Code for users who cannot reach the official installer — [DuckCoding mirror](https://mirror.duckcoding.com/downloads.html)
- AICodeMirror (unverified third-party tutorials): WSL flow runs an environment check script, uninstalls old versions, installs the official npm package, then runs AICodeMirror's config script; Windows flow sets `ANTHROPIC_BASE_URL` / `ANTHROPIC_API_KEY` / `ANTHROPIC_AUTH_TOKEN` as system env vars — [Zhihu tutorial](https://zhuanlan.zhihu.com/p/1977309739806392568)
- A 2026 Aliyun developer article states CC Switch's Windows build disabled its "one-click install" feature, so Claude Code etc. must be installed manually first — [Aliyun article](https://developer.aliyun.com/article/1743160) (third-party, unverified against CC Switch release notes)
- CC Switch's built-in "Connectivity check" tests reachability only and does not send a model request — [cc-switch README](https://github.com/farion1231/cc-switch)

### Inferences
- Bob AI Helper's real streaming test is stronger than CC Switch's reachability check and the vendor wizards' key check; worth surfacing as a selling point.
- Client installation ("you don't have Claude Code / Node yet — install it for me") is the main thing vendor wizards do that Bob AI Helper (per the caller's description) does not. A mirrored installer matters for mainland users.
- Env-var conflict detection is documented as a top failure cause by both MiniMax and OpenRouter; the repo already has an `env_conflicts.rs` in progress, which aligns with this.
- A `doctor`-style single page (tool installed? version? on PATH? config owned by us? env conflicts? prior official login cached?) is a common pattern.

### Gaps
- No evidence found of any helper that handles WSL-vs-Windows dual installs automatically (writing both sides) — only tutorials.
- Whether Zhipu's `doctor` output includes network/latency tests is not documented on the fetched page.

## Q2. Account features inside the helper (balance, usage, plan status, recharge, check-in, announcements, status/latency, prices, alerts)

### Takeaway
Vendor wizards have almost no account features; the account surface lives in (a) the web console, (b) CC Switch's per-provider usage/balance queries shown on cards and in the tray, and (c) Claude Code plugins/statuslines (Zhipu `glm-plan-usage`, OpenRouter cost statusline). No helper found with in-app check-in, announcements, per-group health, or low-balance alerts.

### Cited Findings
- CC Switch shows quotas/balances on provider cards and in the tray (e.g. "5h 94% left"); built in for official subscriptions (Claude, ChatGPT, Gemini, SuperGrok), coding plans (Kimi, Zhipu GLM, MiniMax, Volcengine Ark) and account balances (DeepSeek, OpenRouter, SiliconFlow); other providers via "Configure usage query" or a custom usage script — [cc-switch README](https://github.com/farion1231/cc-switch)
- CC Switch tracks usage even without local routing by scanning each tool's local session logs — [cc-switch README](https://github.com/farion1231/cc-switch)
- Zhipu's official Claude Code plugin repo ships `glm-plan-usage` (query plan quota and usage stats from inside Claude Code) and `glm-plan-bug` (submit feedback; summarizes current conversation context) — [zai-coding-plugins](https://github.com/zai-org/zai-coding-plugins)
- OpenRouter offers an optional Claude Code statusline showing provider, model, cumulative session cost and cache discounts; it replaces any existing statusline and makes one generation-endpoint request per generation — [OpenRouter guide](https://openrouter.ai/docs/cookbook/coding-agents/claude-code-integration.md)
- OpenRouter positions centralized budget controls and an Activity dashboard as the usage surface — [OpenRouter guide](https://openrouter.ai/docs/cookbook/coding-agents/claude-code-integration.md)
- CC Switch local routing has per-tool failover queues with circuit breaker and provider health monitoring — [cc-switch README](https://github.com/farion1231/cc-switch)
- AnyRouter (unverified third-party blogs): sign-up credit and extra credit via invite link — [blog](https://dawnrisingdong.github.io/2025/11/09/AnyRouter-Claude-%E5%85%8D%E8%B4%B9%E4%BD%BF%E7%94%A8), [Juejin](https://juejin.cn/post/7530834009166790683)

### Inferences
- Tray/menu-bar balance ("余额 ¥x / 今日已用") is a proven lightweight pattern (CC Switch) that fits a relay-owned helper well since it already holds the account session.
- In-client usage surfacing (a Claude Code statusline or slash-command plugin showing balance / session cost) is a distinct channel none of the relays found appear to own; a helper can install it as an optional extra.
- Because Bob AI Helper is logged in, it can show things CC Switch cannot: per-group health/latency, announcements, low-balance notification, recharge deep link. No competitor evidence for these inside a helper — they would be differentiators, not catch-up.

### Gaps
- No sourced evidence for check-in (签到), announcements, per-group latency/health pages, price lists, or low-balance alerts inside any relay's helper. new-api consoles are known to have check-in/announcement/pricing pages on the web, but this was not verified in this research.
- Format of CC Switch custom usage scripts (what a relay must expose) not read.

## Q3. Deep-link / QR / one-click import flows from website to desktop tools

### Takeaway
`ccswitch://` is the established deep link: new-api exposes it from the token list, CC Switch provides an online link generator, and it can carry providers, MCP servers, prompts and skill repos. No QR-based desktop import flow was found.

### Cited Findings
- New API token page dropdown -> "CC Switch" -> dialog with app (Claude/Codex/Gemini), name, main model, optional Haiku/Sonnet/Opus -> "Open CC Switch" — [New API docs](https://docs.newapi.ai/en/docs/apps/cc-switch)
- CC Switch deep links import providers, MCP servers, prompts, or add skill repositories; links are built with the generator at ccswitch.io/deplink.html — [cc-switch README](https://github.com/farion1231/cc-switch)
- From CC Switch v4.0.10, an import link clicked while the app is not running is no longer lost; an `apiFormat` parameter and an "switch after import" toggle (default off) were added — [qcode.cc](https://qcode.cc/en/cc-switch-4-aggregate-mode) (third-party description, unverified against official changelog)
- AQBot supports `aqbot://` one-click import from New API; Cherry Studio is described as one-click API key entry — [New API docs](https://docs.newapi.ai/en/docs/apps/cc-switch)
- A third-party npm tool `dsh-ccswitch-importer` exists to import CC Switch providers into DeepSeek Harness — [README](https://raw.githubusercontent.com/wtiaw/dsh-ccswitch-importer/034b6e6dda76355c0a0620985372db7abd289821/README.en.md) (not read in detail)

### Inferences
- Bob AI Helper could register its own URL scheme so the Bob API web console's token page can "open in Bob AI Helper" with token id + group preselected (the app would then fetch the key itself after login, avoiding a key in the URL), and handle cold-start links (the bug CC Switch fixed in 4.0.10).
- Conversely, exporting a Bob API config as a `ccswitch://` link serves users who already live in CC Switch.
- A confirm dialog before applying an imported config, and not auto-switching by default, is the safety norm.

### Gaps
- Exact `ccswitch://` parameter schema not documented on fetched pages.
- No evidence of QR-code or device-code login flows from web to helper.

## Q4. Model selection UX (recommended models, haiku/sonnet/opus slot mapping, context hints)

### Takeaway
Slot mapping is standard: new-api's import dialog and CC Switch both expose main + Haiku/Sonnet/Opus fields; OpenRouter documents per-class env vars plus the `[1m]` suffix for 1M context. Vendor wizards pick the model list for the user.

### Cited Findings
- New API import dialog: Main Model required; Haiku, Sonnet, Opus optional dropdowns — [New API docs](https://docs.newapi.ai/en/docs/apps/cc-switch)
- CC Switch: "Model Mapping" maps Sonnet/Opus/Haiku tiers to the provider's real models via local routing (required for non-Claude models in Claude Desktop); for Claude Code it writes fixed aliases while `/model` still shows the real name — [cc-switch README](https://github.com/farion1231/cc-switch)
- OpenRouter: `ANTHROPIC_DEFAULT_FABLE_MODEL` / `_OPUS_` / `_SONNET_` / `_HAIKU_MODEL` and `CLAUDE_CODE_SUBAGENT_MODEL`; Fable is not listed in `/model` unless its variable is set; `~latest` aliases trigger an `unrecognized_model` warning, pin versioned IDs; `CLAUDE_CODE_ENABLE_GATEWAY_MODEL_DISCOVERY=1` enables the model picker from the gateway — [OpenRouter guide](https://openrouter.ai/docs/cookbook/coding-agents/claude-code-integration.md)
- OpenRouter: "context always shows 200k" is fixed by appending `[1m]` to the slug for 1M-capable models; use chat-capable models only; non-Anthropic models may not work correctly in Claude Code — [OpenRouter guide](https://openrouter.ai/docs/cookbook/coding-agents/claude-code-integration.md)
- MiniMax wizard writes a model catalog for Codex (`~/.codex/mmx-model-catalog.json`) and model lists for Pi, with `--model` to set the default — [MiniMax docs](https://platform.minimax.io/docs/token-plan/agent-setup.md)
- OpenRouter's Codex tutorial recommends a default model family and warns the provider block must be in user-level `~/.codex/config.toml`, not a project-local one — [OpenRouter Codex tutorial](https://openrouter.ai/blog/tutorials/codex-cli-openrouter/) (search summary)

### Inferences
- Useful defaults for a relay helper: a "recommended" preset that fills all Claude Code slots (main, haiku for background tasks, subagent model) from the selected group's available models, with an advanced override; auto-add `[1m]` where the model supports it; warn when a selected model is non-chat or known to misbehave in a given client.
- Gateway model discovery (`CLAUDE_CODE_ENABLE_GATEWAY_MODEL_DISCOVERY`) lets Claude Code's own picker list relay models — worth evaluating if the relay supports the discovery endpoint (not verified for new-api).
- Writing a Codex model catalog (context window / limits per model) as MiniMax does parallels the repo's in-progress `model_limits.rs`.

### Gaps
- Whether new-api serves the endpoint Claude Code's gateway model discovery needs was not checked.
- No evidence on how relays communicate per-model price multipliers at selection time inside a helper.

## Q5. Troubleshooting UX (plain-language errors, diagnostics export, support integration)

### Takeaway
The found pattern is a `doctor` command plus a docs troubleshooting table keyed by symptom; Zhipu additionally has an in-client feedback plugin. No helper with diagnostics-bundle export or built-in support chat was found.

### Cited Findings
- Zhipu: `coding-helper doctor` first; docs note a plugin status issue fixed by `claude update` to 2.0.70+ — [Z.ai docs](https://docs.z.ai/devpack/extension/coding-tool-helper.md)
- Zhipu `glm-plan-bug` plugin submits feedback from inside Claude Code and summarizes the current conversation context — [zai-coding-plugins](https://github.com/zai-org/zai-coding-plugins)
- MiniMax symptom table: command missing (Node < 18), tool not detected (PATH of current terminal), install fails (npm EACCES), tool still reaches another service (env vars override), custom Codex catalog (wizard refuses) — [MiniMax docs](https://platform.minimax.io/docs/token-plan/agent-setup.md)
- OpenRouter symptom table: model-not-found = credential conflict (`/logout`, empty `ANTHROPIC_API_KEY`); auth errors; 404 from `/v1` suffix; `.env` files don't work for Claude Code; key variable must be defined before the line that references it — [OpenRouter guide](https://openrouter.ai/docs/cookbook/coding-agents/claude-code-integration.md)
- Chinese tutorials frame the common failures as 401 / 402 / 429, wrong model name, wrong base URL — [CSDN tutorial](https://aicoding.csdn.net/6a41431f10ee7a33f283772f.html) (third-party)
- CC Switch includes a "Rectifier" that fixes certain requests some upstreams cannot handle — [cc-switch README](https://github.com/farion1231/cc-switch)

### Inferences
- A symptom -> cause -> one-click-fix mapping (401 key invalid/expired -> re-pick token; 402/余额不足 -> recharge link; 429 -> group rate limit, suggest another group; 404 -> base URL suffix; model not found -> group lacks model) fits the home-page non-technical audience; the repo's new `testFailure.ts` suggests this is already underway.
- A "copy diagnostics" button (redacted: client versions, config ownership, env conflicts, last test result, group, request id) that the user pastes into the QQ/WeChat group would be new relative to everything found.
- Detecting a cached official login (Keychain OAuth for Claude Code) as a conflict source is explicitly called out by OpenRouter.

### Gaps
- No evidence of any helper exporting a diagnostics bundle or embedding a support channel.

## Q6. Growth features (invite/referral, community entry, in-app tutorials)

### Takeaway
Growth in this ecosystem runs through CC Switch sponsor slots with promo codes/referral links and through sign-up/invite credits on the relay site; no in-helper referral or tutorial features were found.

### Cited Findings
- CC Switch sponsor blurbs carry referral links and promo codes (PackyCode 10% off with code "cc-switch"; Right Code 25% pay-as-you-go credit on top-ups for cc-switch users; many others with trial credit) — [cc-switch README](https://github.com/farion1231/cc-switch), [fork README](https://github.com/hidoos/cc-switch), [fork README (Right Code)](https://github.com/Just-CJ/cc-switch)
- AnyRouter sign-up and invite-link bonus credits (amounts differ across blogs; unverified) — [blog](https://dawnrisingdong.github.io/2025/11/09/AnyRouter-Claude-%E5%85%8D%E8%B4%B9%E4%BD%BF%E7%94%A8), [Juejin](https://juejin.cn/post/7530834009166790683)
- SiliconFlow publishes its own doc page for using SiliconCloud in CC Switch — [SiliconFlow docs](https://docs.siliconflow.cn/en/usercases/use-siliconcloud-in-ccswitch) (title only)
- Zhipu ships an official Claude Code plugin marketplace repo as an ecosystem hook — [zai-coding-plugins](https://github.com/zai-org/zai-coding-plugins)

### Inferences
- Getting Bob API listed as a CC Switch preset (and publishing a "use Bob API in CC Switch" page) is a cheap acquisition channel alongside the own helper.
- In-helper invite link/QR with copy button and showing invite rewards is unoccupied territory among helpers found.

### Gaps
- No data on effectiveness of these channels; no evidence of in-app tutorials in any helper.

## Q7. Deduplicated feature ideas worth borrowing

### Takeaway
The highest-value borrowings are: client installation + doctor page, env/login conflict detection with one-click fix, deep-link import from the web console, tray balance, and full slot/model-limit presets; the rest are differentiators only a logged-in relay helper can offer.

### Cited Findings
- (All items below derive from the cited findings in Q0–Q6; sources: [Z.ai docs](https://docs.z.ai/devpack/extension/coding-tool-helper.md), [MiniMax docs](https://platform.minimax.io/docs/token-plan/agent-setup.md), [New API docs](https://docs.newapi.ai/en/docs/apps/cc-switch), [cc-switch README](https://github.com/farion1231/cc-switch), [OpenRouter guide](https://openrouter.ai/docs/cookbook/coding-agents/claude-code-integration.md), [zai-coding-plugins](https://github.com/zai-org/zai-coding-plugins).)

### Inferences
Seen in competitors (catch-up):
1. Install missing clients from the helper (Claude Code, Codex; Node if needed), showing the exact official installer command before running, with a mirror fallback and "skip install, still write config" (Zhipu, MiniMax, DuckCoding).
2. `doctor` / health page: installed? version? on PATH in the user's shell? config ours or foreign? env-var overrides? cached official login? (Zhipu, MiniMax, OpenRouter).
3. Env-var and prior-login conflict detection with one-click fix (MiniMax + OpenRouter list it as top failure cause).
4. Dry-run / preview of the exact file changes before writing; timestamped backup; rollback of all files if any step fails; refuse to touch a custom Codex model catalog (MiniMax).
5. Custom URL scheme: web console token page -> "open in Bob AI Helper"; survive cold start; confirm dialog; do not auto-switch by default (new-api + CC Switch 4.0.10).
6. Export to `ccswitch://` and get listed as a CC Switch preset; publish a "Bob API in CC Switch" doc (SiliconFlow, sponsors).
7. Full Claude Code slot mapping (main / opus / sonnet / haiku / subagent) with a recommended preset; `[1m]` handling; pin versioned model IDs; Codex model catalog with limits (new-api dialog, CC Switch, OpenRouter, MiniMax).
8. Balance/quota on the card and in the tray/menu bar (CC Switch).
9. Usage from local session logs (per-client, per-model) without proxying (CC Switch).
10. Optional in-client surfaces: Claude Code statusline showing balance/session cost; slash-command plugin for usage and for feedback (OpenRouter statusline, Zhipu plugins).
11. Key-type / plan-type question up front when keys are billed differently (MiniMax) — for Bob API: group choice explained in plain words.
12. Non-interactive CLI mode with JSON output for power users/CI (MiniMax).
13. MCP / plugin / skills provisioning as an optional step (Zhipu wizard, CC Switch deep links).
14. Failover between groups/endpoints with health monitoring (CC Switch local routing) — only relevant where a local bridge already exists.

Not seen in any helper found (differentiators for a logged-in relay companion):
15. Per-group health and latency shown at selection time; suggest a healthier group on 429/5xx.
16. Low-balance and plan-expiry notifications; recharge link from the failure message.
17. Announcements / incident banner pulled from the relay.
18. Plain-language error mapping with a one-click fix per error class.
19. Redacted "copy diagnostics" for pasting into the community group.
20. In-app invite link/QR and check-in.

### Gaps
- Items 15–20 are unevidenced among competitors because official consoles/helpers of the relays themselves (PackyCode, 88code, AnyRouter, AICodeMirror, yescode, Right Code) could not be reached; one of them may already do some of this.
- linux.do / V2EX / Bilibili user reviews were not reached in this pass; no user-sentiment evidence on which helper features matter most.
