# Local proxy / protocol-bridge / router tools for AI coding clients (state as of 2026-11-29)

Notes on method: star counts and versions were read from the live GitHub pages on 2026-11-29 unless stated otherwise. Where a page did not show a release date or version, that is said explicitly. Feature descriptions only; no account-sharing or terms-circumvention procedures are recorded. Several of these tools (CLIProxyAPI family, Antigravity Manager, copilot-api, ccproxy-api) exist mainly to reuse consumer subscriptions through OAuth; that part is out of scope for borrowing and is only mentioned where it explains a feature (for example quota dashboards).

## Q0. Tool inventory: what each tool does, popularity, distinctive user-facing features

### Takeaway
The category has consolidated around two very large projects (CLIProxyAPI at about 59.6k stars, claude-code-router at about 38.4k, Antigravity Manager at about 34.4k) plus a long tail of GUI wrappers; by late 2026 claude-code-router itself has become a desktop app with a SQLite-backed management UI, client keys with quotas, and full request observability, so "CLI router + JSON file" is no longer the state of the art. Cursor bridges remain small, version-sensitive projects (tens of stars), with different trade-offs around trust and networking.

### Cited Findings

**claude-code-router (musistudio) — v3.x desktop app + `ccr ui`**
- 38.4k stars, 3.2k forks, 935 open issues, MIT; latest version shown v3.1.6 (release date not shown on the page) — [GitHub README](https://github.com/musistudio/claude-code-router)
- A third-party guide recorded 36,349 stars and v3.0.18 dated 2026-07-31 as of August 2026 (aggregator, not primary) — [search summary of morphllm/opper guides](https://www.morphllm.com/claude-code-router)
- Now ships as a desktop app (Windows, Linux AppImage, macOS arm64/Intel); gateway listens on `http://127.0.0.1:3456` by default; CLI install runs `ccr ui` with the management UI on `http://127.0.0.1:3458`; Docker also offered with a warning to read the deployment guide before exposing remotely — [GitHub README](https://github.com/musistudio/claude-code-router)
- Supported agents listed: Claude Code, Claude Design, Codex, Grok CLI, Kimi CLI, Kilo Code, OpenCode, Pi, ZCode and WorkBuddy — [GitHub README](https://github.com/musistudio/claude-code-router)
- Protocols: OpenAI Chat/Responses, Anthropic Messages, Gemini Generate Content/Interactions; provider presets for OpenRouter, DeepSeek, SiliconFlow, Moonshot, Kimi Code, Mistral, Z.AI, Bailian and custom endpoints — [GitHub README](https://github.com/musistudio/claude-code-router)
- Feature groups in the README: agent profiles (model overrides, scopes, env settings, CLI/app launch entries, multi-instance); providers (presets, protocol probing, model discovery, connectivity checks, local login import, single keys and credential pools); routing (searchable model catalog, conditions on headers and bodies, prefixes, rewrites, retries, ordered fallbacks); extensions (fusion models, ToolHub, built-in browser automation, plugins, virtual models); access and quotas (separate CCR client keys with expiration and local request/token/image limits); observability (request/response details, resolved provider/model/credential, latency, tokens, estimated cost, tool calls, agent traces); AgentClaw relay to Weixin iLink, WeCom, Slack, Discord, Telegram, LINE, Feishu, DingTalk — [GitHub README](https://github.com/musistudio/claude-code-router)
- v3 stores providers, routing rules and fallbacks in `~/.claude-code-router/config.sqlite` edited through the UI; the older `ccr code` command and simple config-file routing described in older tutorials are reported gone (secondary guides, not verified against the primary docs) — [opper.ai guide](https://opper.ai/blog/claude-code-router)

**CLIProxyAPI (router-for-me) and its management surface**
- 59.6k stars, 9.2k forks, 5,293 commits, MIT; release version/date not shown on the fetched page — [GitHub README](https://github.com/router-for-me/CLIProxyAPI)
- Exposes OpenAI-compatible (incl. Responses), Gemini-compatible (incl. Interactions), Claude-compatible, Codex and Grok-compatible endpoints; streaming, non-streaming and WebSocket responses; function calling; multimodal text+image input; OpenAI-compatible upstreams such as OpenRouter configurable — [GitHub README](https://github.com/router-for-me/CLIProxyAPI)
- Round-robin multi-account load balancing; management API (MANAGEMENT_API.md); reusable Go SDK for embedding the proxy — [GitHub README](https://github.com/router-for-me/CLIProxyAPI)
- No built-in web UI; README points to a separate management center (CPAMC) and third-party dashboards; usage statistics were removed from the core in v6.10.0 and users are directed to external tools (CPA Usage Keeper, CPA-Manager-Plus) — [GitHub README](https://github.com/router-for-me/CLIProxyAPI)
- The README lists 30+ derived projects, including menu-bar apps (vibeproxy, Quotio, Infinitus, Ebb), tray launchers (CLIProxyAPI Tray, CPA-Tray-Powershell with update checks and rollback, CLIProxy Quota Tray), web dashboards (CPA-XXX Panel with health checks/monitoring/logs/statistics; CLIProxyAPI Dashboard on Next.js+PostgreSQL; panel4cliproxyapi with a streaming playground), quota tools (Quota Inspector, Pool Watch, cc-status-line) and ports (9Router with "auto-fallback combos", OmniRoute with smart routing/fallbacks/rate limits/caching, cliproxy-rs with a `soonest-reset` routing strategy) — [GitHub README](https://github.com/router-for-me/CLIProxyAPI)

**EasyCLI / EasyCLIProxyAPI (router-for-me)**
- 3.8k stars, 342 forks, 87 open issues; not archived; Tauri + React + Rust — [GitHub](https://github.com/router-for-me/EasyCLI)
- Manages a bundled local core or connects to an external instance "on this computer, on a private network, or in the cloud"; can install bundled or latest core and switch download sources; update checks at startup do not auto-install (background download is opt-in); stays in the macOS menu bar or Windows tray; auth-file upload/download/inspect; API key management with remarks; OpenAI-compatible provider workspace; usage and token analytics; agent client configuration (Claude Code, Codex); plugin management — [GitHub](https://github.com/router-for-me/EasyCLI)

**VibeProxy (automazeio)**
- 3.4k stars, 227 forks, MIT; native SwiftUI macOS menu-bar app, macOS 13+; code signed and notarized; Sparkle auto-update daily since v1.6 — [GitHub](https://github.com/automazeio/vibeproxy)
- Start/stop the proxy from the menu bar with an active/inactive icon; one-click "Connect" per provider; multi-account status and availability monitoring; provider enable/disable with "instant hot reload"; user overrides in `~/.cli-proxy-api/config.yaml` merged into `merged-config.yaml` without restart; default port 8317 bound to `127.0.0.1` only, LAN access is an explicit setting — [GitHub](https://github.com/automazeio/vibeproxy)
- README notes that configuring Codex with an explicit custom provider breaks some ChatGPT-native features such as Quick Chat (their issue #544) — [GitHub](https://github.com/automazeio/vibeproxy)

**ProxyPal (heyhuynhgiabuu)**
- SolidJS + TypeScript + Tailwind front end, Rust/Tauri v2 backend, CLIProxyAPI as engine; macOS arm64/x64, Windows x64, Linux .deb; macOS build unsigned — [README](https://raw.githubusercontent.com/heyhuynhgiabuu/proxypal/main/README.md)
- Detects installed CLI agents and configures them automatically; usage analytics (requests, tokens, success rates, estimated savings); request monitor listing every API request with response time and status code; local endpoint `http://localhost:8317/v1`; works with Cursor, Cline, Continue, Claude Code, OpenCode — [README](https://raw.githubusercontent.com/heyhuynhgiabuu/proxypal/main/README.md)

**Quotio (nguyenphutrong)**
- macOS 14+ menu-bar app plus CLI (macOS, Linux x64); menu bar shows quota usage; dashboard shows local proxy status and quota summaries; quota limits and reset windows viewable in menu bar, app, terminal, JSON output or a loopback REST API; detects and configures coding agents "while preserving existing user settings" (Claude Code, Codex CLI, Amp, OpenCode, Factory Droid); notifications and automatic updates; iOS companion in development that connects over HTTPS on LAN/VPN with a read-only device credential — [README](https://raw.githubusercontent.com/nguyenphutrong/quotio/master/README.md)
- A search summary of an older README version lists Dashboard/Quota/Logs views and settings for port, routing strategy (round robin or fill-first) and auto-start; the current README no longer spells these out (unverified for the current version) — [README](https://raw.githubusercontent.com/nguyenphutrong/quotio/master/README.md)
- "Quotio Desktop" is a separate Tauri port for Windows/macOS/Linux — [CLIProxyAPI README](https://github.com/router-for-me/CLIProxyAPI)

**Antigravity Manager / Antigravity Tools (lbjlaq)**
- 34.4k stars, 3.6k forks, 1.6k open issues; v5.0.4 dated 2026-11-20; CC BY-NC-SA 4.0 (non-commercial); Tauri v2 + React + Rust with an Axum gateway and local SQLite; also headless Docker and Termux builds
- Antigravity Manager combines a quota dashboard, account status, tiered model routing, cheaper models for background work and one-click client configuration. The web console has separate access controls.
- A "Zero-Proxy Manager" edition exists that only switches accounts and monitors quota, without running a local proxy
- v5.0.4 changelog: canonical `finishReason: "STOP"`/`[DONE]` for thought-only streams, preserved `MAX_TOKENS` semantics on truncation, enforced `type: array` on nested tool schemas, sticky-session deadlock fixes; the gateway also modifies prompts, which users may not expect

**copilot-api (ericc-ch)**
- 4.2k stars, 674 forks; no release version shown
- It provides chat, embedding, model discovery, token-counting and usage views.
- Its interface includes a setup wizard, request pacing, queueing, manual approval and terminal usage reports.
- The author describes the integration as unofficial and potentially incompatible with future service changes.

**LiteLLM proxy as used with Claude Code**
- Claude Code is pointed at the proxy with `ANTHROPIC_BASE_URL` (unified `/v1/messages` endpoint or `/anthropic` pass-through) and `ANTHROPIC_AUTH_TOKEN` holding a master or virtual key; `ANTHROPIC_DEFAULT_OPUS_MODEL` / `_SONNET_MODEL` / `_HAIKU_MODEL` choose defaults; `model_name` in `config.yaml` is the alias Claude Code sees and must match exactly; virtual keys are limited to assigned models; an `apiKeyHelper` script can supply rotating tokens — [LiteLLM Claude Code tutorial](https://docs.litellm.ai/docs/tutorials/claude_responses_api)
- Caveats documented there: tool search is disabled when `ANTHROPIC_BASE_URL` is not a first-party host unless `ENABLE_TOOL_SEARCH=true`; the `[1m]` suffix is stripped by Claude Code before reaching the proxy; `CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS` changes auto-mode behaviour and token usage — [LiteLLM Claude Code tutorial](https://docs.litellm.ai/docs/tutorials/claude_responses_api)

**y-router (luohy15)**
- Anthropic-to-OpenAI translation layer for Claude Code with OpenRouter, deployed as a Cloudflare Worker (some guides run it locally via Docker Compose on port 8787); about 384 stars, MIT, last push seen July 2025, so likely stale; credits claude-code-router and claude-code-proxy as inspiration (figures from aggregator pages, not the repo) — [sourcepulse listing](https://www.sourcepulse.org/projects/13162183); [setup guide](https://script-kit.github.io/claude-research/integrations/y-router/setup-guide)

**ccproxy (two unrelated projects)**
- The first ccproxy is a 362-star diagnostic proxy with rule-based routing, request comparison and a local inspector.
- The second ccproxy is a 279-star plugin-based gateway with protocol translation, request diagnostics, usage and pricing analytics, a dashboard and approval controls.

**Cursor custom-model bridges and patch tools**
- One 60-star desktop bridge offers a model picker, per-model generation settings, a connection test, a seven-day usage chart and settings recovery. It changes system networking and trust settings, which affects the whole device.
- Search summaries mentioned other forks with desktop, extension or hosted components. Their maintenance status and compatibility were not independently verified.

### Inferences
- The GUI wrappers differentiate almost entirely on four things: quota/usage visibility, one-click client configuration, tray/menu-bar start-stop, and auto-update of the bundled core. None of them differentiates on protocol conversion, which they inherit from the engine.
- Bob AI Helper keeps its Cursor bridge on the local machine and scopes changes to the client. What changes on the device, and whether traffic leaves it, are useful differences to show before setup.
- claude-code-router v3 listing WorkBuddy as a supported agent means it now overlaps directly with Bob AI Helper's primary home-page card.

### Gaps
- Exact release dates for claude-code-router v3.1.6, CLIProxyAPI, copilot-api, VibeProxy, ProxyPal, Quotio and EasyCLI were not visible on fetched pages.
- Star counts for ProxyPal and Quotio were not captured.
- The classic claude-code-router `Router` keys (`default`, `background`, `think`, `longContext`, `longContextThreshold`, `webSearch`, `image`), transformer list, custom router script, subagent model tag, `/model` switching and status line are known from the v1/v2 README (training knowledge, pre-2026) but were NOT re-verified; the v3 README no longer documents them and secondary guides say the config-file workflow was replaced. Treat as historical/unverified for v3.
- Whether CLIProxyAPI still has Amp-specific routing, model aliasing and config hot reload in the core was not confirmed from the README.
- No linux.do / V2EX / Reddit / HN threads were retrieved; the search tool returned mostly SEO guides.

## Q1. Routing features: per-task routing, model mapping, fallback chains, failover, load balancing, retry policies

### Takeaway
The most complete documented routing model is LiteLLM's (typed fallbacks, per-error retry policies, cooldowns, pre-call checks); the desktop tools implement a simpler subset: ordered fallbacks, provider availability checks, backoff, and cheap-model downgrade for background requests. Condition-based routing on request headers/body (claude-code-router v3) has replaced fixed "scenario slots".

### Cited Findings
- claude-code-router v3: routing with "conditions on headers and bodies; prefixes; rewrites; retries; ordered fallbacks", plus credential pools per provider and "virtual models" / "fusion models" — [GitHub README](https://github.com/musistudio/claude-code-router)
- LiteLLM: `fallbacks` (ordered list per model group), `context_window_fallbacks`, `default_fallbacks`, `max_fallbacks`, `num_retries`, `model_group_retry_policy` with per-error counts such as `RateLimitErrorRetries`, `allowed_fails` + `cooldown_time` to take a deployment out of rotation, `routing_strategy` (e.g. `latency-based-routing`), `order` for priority tiers, `enable_pre_call_checks` comparing input size to `model_info.max_input_tokens`, vision filtering via `supports_vision: false`, and `timeout` / `stream_timeout` / `request_timeout` as per-attempt budgets — [LiteLLM reliability docs](https://docs.litellm.ai/docs/proxy/reliability)
- LiteLLM spend logs record `attempted_fallbacks` and `original_model_group` so a user can see which requests were served by a fallback; fallback to another provider drops earlier encrypted reasoning state — [LiteLLM reliability docs](https://docs.litellm.ai/docs/proxy/reliability)
- Antigravity Manager offers model-family mappings, priority tiers, account status and cheaper models for background tasks.
- CLIProxyAPI: round-robin across multiple accounts; ports add `soonest-reset` (cliproxy-rs), routing weights (Ebb), "auto-fallback combos" (9Router) — [GitHub README](https://github.com/router-for-me/CLIProxyAPI)
- VibeProxy supports multi-account management and applies provider changes without restarting.
- ccproxy applies ordered routing rules to requests.
- ccproxy-api combines provider health checks with shared model aliases.
- copilot-api supports request pacing and queueing.
- LiteLLM + Claude Code: model aliasing is by exact `model_name` match, and Claude Code's three tier env vars map opus/sonnet/haiku to proxy aliases — [LiteLLM tutorial](https://docs.litellm.ai/docs/tutorials/claude_responses_api)
- Cursor bridge projects differ in whether users can choose the models displayed in the client.

### Inferences
- For a relay-API app the relevant subset is: (a) model alias table per client, (b) context-window-aware fallback (long prompt goes to a larger-context model), (c) ordered fallback with cooldown on 429/5xx, (d) cheap-model downgrade for background/title/summary calls, (e) a visible "served by fallback" marker in the log.
- A context-window error can warrant a larger model. An unavailable service can warrant backoff or an approved fallback. A policy refusal should remain visible.

### Gaps
- Whether claude-code-router v3 still has named scenarios (background/think/longContext/webSearch) as presets, or only generic conditions, is unverified.
- No primary documentation was fetched for 9Router or OmniRoute routing semantics.

## Q2. Protocol conversion: Anthropic Messages <-> OpenAI Chat/Responses <-> Gemini; thinking, tool calls, images, prompt caching

### Takeaway
Three-way conversion (Anthropic Messages, OpenAI Chat + Responses, Gemini) is now table stakes; the recurring breakage is in reasoning/thinking parameters combined with tool calls, stream termination semantics, and nested tool-schema validity. Almost nothing public documents how these tools handle prompt caching.

### Cited Findings
- claude-code-router v3 covers OpenAI Chat/Responses, Anthropic Messages and Gemini Generate Content/Interactions, with "protocol probing" of a provider endpoint and model discovery — [GitHub README](https://github.com/musistudio/claude-code-router)
- CLIProxyAPI covers OpenAI (incl. Responses), Gemini (incl. Interactions), Claude, Codex and Grok formats with streaming, non-streaming and WebSocket responses, tools and image input — [GitHub README](https://github.com/router-for-me/CLIProxyAPI)
- ccproxy-api exposes all three formats per provider adapter
- copilot-api includes token counting for Anthropic-format messages.
- Reasoning-parameter failures in claude-code-router's tracker: "GPT-5 crashes with 'Unknown parameter: reasoning' in 'think mode'" (#652, opened 2025-08-20, open); "DeepSeek V4 Pro + thinking mode + tool calls: 400 error from API, no working workaround" (#1378, 2026-05-05, open); "Can't use gemini-3-pro-preview from Openrouter" (#1024, 2025-11-22, open) — [CCR issues](https://github.com/musistudio/claude-code-router/issues?q=is%3Aissue+sort%3Areactions-%2B1-desc)
- Antigravity Manager v5.0.4 fixes show the stream edge cases: thought-only streams must still end with a canonical finish reason and `[DONE]`; truncation must preserve `MAX_TOKENS` semantics; nested tool schemas need `type: array` enforced
- Antigravity Manager recommends pinning a Claude Code client version because newer clients need a gateway build with "stream hang prevention"
- LiteLLM: falling back across providers or keys drops reasoning state because the new provider cannot decrypt it; `encrypted_content_affinity` mitigates this — [LiteLLM reliability docs](https://docs.litellm.ai/docs/proxy/reliability)
- LiteLLM docs list a separate "prompt cache routing" tutorial and a provider compatibility matrix for Claude Code features (content not fetched) — [LiteLLM tutorial](https://docs.litellm.ai/docs/tutorials/claude_responses_api)
- Cursor forum: a thread reports Cursor sending Responses-style payloads to `/v1/chat/completions` under the base-URL override, breaking strict proxies — [Cursor forum](https://forum.cursor.com/t/requests-are-sent-to-incorrect-endpoint-when-using-base-url-override/144894)
- One Cursor bridge supports tool messages while tool execution stays in the client. Features such as titles, Tab suggestions and commit messages still depend on native services.
- ccproxy reports compatibility constraints for streaming and generation parameters in its Codex backend.

### Inferences
- A bridge should carry a per-model capability table (supports reasoning param, reasoning + tools together, image input, max output tokens, Responses vs Chat) and strip or rewrite unsupported fields before forwarding, rather than letting the upstream return a 400.
- A bridge that accepts both Chat-shaped and Responses-shaped bodies on the same path is more robust against Cursor's behaviour.
- A stream watchdog (first-byte timeout, idle timeout, guaranteed terminal event) addresses the single most-commented complaint class (hangs).

### Gaps
- No reliable public source was found describing how claude-code-router v3, CLIProxyAPI or Antigravity Manager translate `cache_control` / prompt caching, or how they report cached tokens.
- Image handling details (size limits, URL vs base64 conversion) were only seen for Antigravity Manager's image generation, not for input images.

## Q3. Observability: request logs, token/cost statistics, latency charts, live traffic, error diagnostics

### Takeaway
Users treat usage statistics as a core feature: CLIProxyAPI removing them from the core in v6.10.0 produced two of its most-commented issues. The strongest designs record, per request, the resolved provider/model/credential, latency, tokens, estimated cost and tool calls, and offer replay or diff tools for debugging.

### Cited Findings
- claude-code-router v3 observability: "request/response details, resolved provider/model/credential, latency, tokens, estimated cost, tool calls, and agent traces" — [GitHub README](https://github.com/musistudio/claude-code-router)
- CLIProxyAPI removed usage statistics in v6.10.0; issues "要求还原统计功能" (#3200, 2026-05-04, 42 comments) and "为什么要删除使用统计，应该加回使用统计并且可以在docker中持久化" (#3187, 2026-05-02, 22 comments) asked for them back with persistence — [CLIProxyAPI README](https://github.com/router-for-me/CLIProxyAPI); [CLIProxyAPI issues](https://github.com/router-for-me/CLIProxyAPI/issues?q=is%3Aissue+sort%3Acomments-desc)
- ProxyPal: usage analytics (requests, tokens, success rates, estimated savings) and a request monitor with response times and status codes — [README](https://raw.githubusercontent.com/heyhuynhgiabuu/proxypal/main/README.md)
- ccproxy-api includes request diagnostics, DuckDB-backed analytics, metrics, pricing and a dashboard.
- ccproxy offers comparison and export of diagnostic data. Shared exports need credential and prompt redaction.
- copilot-api shows usage in its terminal and web views.
- Yimikami/cursor-byok: per-model token totals and a 7-day chart from saved per-turn summaries; no cost estimates
- Quotio: quota limits and reset windows in the menu bar, app, terminal, JSON and a loopback REST API — [README](https://raw.githubusercontent.com/nguyenphutrong/quotio/master/README.md)
- EasyCLI: usage and token analytics in the desktop app — [GitHub](https://github.com/router-for-me/EasyCLI)
- LiteLLM spend logs include `attempted_fallbacks` and `original_model_group`; the Claude Code tutorials list cost tracking and a "budget status line" — [LiteLLM reliability docs](https://docs.litellm.ai/docs/proxy/reliability); [LiteLLM tutorial](https://docs.litellm.ai/docs/tutorials/claude_responses_api)

### Inferences
- Statistics must persist locally across restarts and upgrades (SQLite is the common choice: claude-code-router v3, Antigravity Manager).
- "Before vs after conversion" request comparison and "copy as curl" are low-cost, high-value diagnostics for a bridge whose main failure mode is translation mismatch; both need secret redaction.
- A balance or quota indicator in the tray is what users of the wrapper apps look at most; for a relay API the equivalent is account balance plus today's spend.

### Gaps
- No screenshots or detailed docs of the claude-code-router v3 log viewer were fetched, so the exact UI (filters, live tail, charts) is unverified.
- No evidence was gathered on log retention, redaction of prompts/keys in logs, or export formats for the GUI wrappers.

## Q4. GUI/UX: tray status, one-click start/stop, auto-start, port conflicts, health checks, auto-configuring clients

### Takeaway
The common pattern is a tray/menu-bar app with a status icon, one-click start/stop, automatic detection and configuration of installed clients, and managed updates of the engine. Hot-reload of config without restart and clean restore of client settings on stop are the features that are called out as selling points.

### Cited Findings
- VibeProxy: menu-bar start/stop with active/inactive icon; one-click Connect; Sparkle daily auto-update; config merge with hot reload; signed and notarized — [GitHub](https://github.com/automazeio/vibeproxy)
- ProxyPal: detects installed CLI agents and sets them up automatically — [README](https://raw.githubusercontent.com/heyhuynhgiabuu/proxypal/main/README.md)
- Quotio: detects and configures agents "while preserving existing user settings"; notifications; automatic updates — [README](https://raw.githubusercontent.com/nguyenphutrong/quotio/master/README.md)
- EasyCLI: tray/menu bar persistence; choose bundled or latest core and switch download sources; update checks do not auto-install unless the user opts in; manages either a local core or a remote instance; listener changes require a restart — [GitHub](https://github.com/router-for-me/EasyCLI)
- CPA-Tray-Powershell offers update checks with rollback; CPA-XXX Panel offers health checks — [CLIProxyAPI README](https://github.com/router-for-me/CLIProxyAPI)
- claude-code-router v3: agent profiles with CLI and app launch entries and multi-instance workflows; provider "connectivity checks", "protocol probing" and "model discovery" — [GitHub README](https://github.com/musistudio/claude-code-router)
- Antigravity Manager: one-click sync to client configs; "best account" recommendation on the dashboard
- copilot-api offers a guided client launch.
- A Cursor bridge offers connection tests, restoration of settings after stopping, and recovery of backups after an interruption.
- Packaging friction called out by the projects themselves: unsigned macOS builds blocked by Gatekeeper (ProxyPal, Antigravity Manager "damaged" message); Linux Wayland black-window workarounds; Docker env var `WEB_PASSWORD` silently overriding UI changes (Antigravity Manager) — [ProxyPal README](https://raw.githubusercontent.com/heyhuynhgiabuu/proxypal/main/README.md)

### Inferences
- "Process-scoped launch" (start the client with env vars for one session instead of rewriting its global config) is a second configuration mode several tools offer (copilot-api command, claude-code-router launch entries) and complements Bob AI Helper's file-writing approach.
- When an environment variable or external file overrides what the UI shows, the UI should say so; this is the same class of problem as Bob AI Helper's new `env_conflicts` module.
- Crash-safe restore (recover backups at next launch if the app was killed while a patch or setting was applied) is explicitly implemented by cursor-byok and is directly applicable to a reversible Cursor patch.

### Gaps
- No tool's documentation fetched here describes port-conflict handling (auto-pick a free port, show the owning process) or auto-start at login in detail; Quotio's auto-start and port settings appear only in an older README summary.
- No source confirmed how any wrapper surfaces "client is running and needs restart to pick up config".

## Q5. Security practices: local auth tokens, key storage, binding to localhost

### Takeaway
Nearby tools commonly bind to loopback by default, with LAN access as an explicit choice. Some also support expiring keys with local quotas. The remaining differences include authentication, secret storage, diagnostic exposure and the scope of any device trust changes.

### Cited Findings
- claude-code-router v3: "separate CCR client keys with expiration and local request, token, and image limits"; gateway on `127.0.0.1:3456`, UI on `127.0.0.1:3458`; warns to read the deployment guide before exposing remotely — [GitHub README](https://github.com/musistudio/claude-code-router)
- An open claude-code-router issue flags a Node DEP0190 child-process shell warning as a security concern (#908, 2025-10-13, open) — [CCR issues](https://github.com/musistudio/claude-code-router/issues?q=is%3Aissue+sort%3Areactions-%2B1-desc)
- VibeProxy binds port 8317 to `127.0.0.1` only; LAN access is a setting — [GitHub](https://github.com/automazeio/vibeproxy)
- Antigravity Manager: `API_KEY` for the gateway, `WEB_PASSWORD` for the web console, `--no-web` to reduce LAN attack surface
- The copilot-api README leaves access controls unclear. Diagnostic exposure and network reach are important parts of its security review.
- One Cursor bridge relies on operating-system file permissions for stored keys and changes device-wide networking and trust settings.
- Quotio: secrets do not need to be copied into project files; iOS companion uses a read-only device credential over HTTPS on LAN/VPN — [README](https://raw.githubusercontent.com/nguyenphutrong/quotio/master/README.md)
- LiteLLM: virtual keys scoped to assigned models; `enforce_fallback_model_access` and `enforce_fallback_budget` on by default so a fallback cannot bypass a key's limits — [LiteLLM tutorial](https://docs.litellm.ai/docs/tutorials/claude_responses_api); [LiteLLM reliability docs](https://docs.litellm.ai/docs/proxy/reliability)
- ccproxy reports a credential-handling failure mode. Gateways should stop a request locally if authentication fails.
- ccproxy-api and copilot-api offer interactive approval for privileged actions or individual requests.
- An independent article "Claude Code Router Review: Is It Safe? [2026]" exists; its content was not retrieved — [stationx](https://app.stationx.net/articles/claude-code-router-review)

### Inferences
- Bob AI Helper's existing controls (instance token, origin checks, rate limits, same-OS-user process auth, OS keychain storage) are already stronger than most tools surveyed; the gap versus claude-code-router v3 is user-visible per-client keys with expiry and local quotas.
- Never forwarding a placeholder/sentinel credential upstream on failure (fail closed locally) is a concrete rule worth checking in the bridges.
- A local bridge that modifies prompts (as Antigravity Manager's injected mandate does) should disclose it; "the bridge does not alter your prompt" is a trust claim worth being able to make.

### Gaps
- CLIProxyAPI's default bind address, management-key handling and client API key model were not confirmed from primary docs in this pass.
- No public security audit of any of these tools was retrieved.

## Q6. Common user complaints a better tool could solve

### Takeaway
Complaints cluster into six technical themes: requests that hang with no feedback, opaque 429/quota/auth errors, reasoning + tool-call 400s on new models, breakage after client or upstream updates, removed or non-persistent statistics, and configuration difficulty. For Cursor specifically, the built-in base-URL override is unreliable and cannot reach localhost.

### Cited Findings
- Hangs: "Codex 认证下使用 GPT 模型频繁卡死无响应" is CLIProxyAPI's most-commented issue (#3530, 2026-05-28, 150 comments) — [CLIProxyAPI issues](https://github.com/router-for-me/CLIProxyAPI/issues?q=is%3Aissue+sort%3Acomments-desc)
- Opaque quota/rate-limit errors: "Resource has been exhausted (e.g. check quota)" (#903, 59 comments) and "Rate Limited (HTTP 429) Despite Available Quota" (#1015, 51 comments); "auth_unavailable: no auth available ... 使用途中经常500" (#1222, 23 comments) — [CLIProxyAPI issues](https://github.com/router-for-me/CLIProxyAPI/issues?q=is%3Aissue+sort%3Acomments-desc)
- Usability: an open issue titled "能否再难用一点?!" has 55 comments (#1564, opened 2026-02-12) — [CLIProxyAPI issues](https://github.com/router-for-me/CLIProxyAPI/issues?q=is%3Aissue+sort%3Acomments-desc)
- Statistics removal backlash (#3200, #3187) — [CLIProxyAPI issues](https://github.com/router-for-me/CLIProxyAPI/issues?q=is%3Aissue+sort%3Acomments-desc)
- Missing client integrations requested: "Cursor support" (#573, 21 comments), "Amp Neo Support" (#3246) — [CLIProxyAPI issues](https://github.com/router-for-me/CLIProxyAPI/issues?q=is%3Aissue+sort%3Acomments-desc)
- claude-code-router: model/provider compatibility requests dominate (Kimi K2 #245, Cerebras #407, Copilot #119, DeepSeek #1048/#1378, Gemini via OpenRouter #1024); reasoning-parameter errors (#652, #1378); `ANTHROPIC_AUTH_TOKEN` conflicts; requests for per-provider custom headers and platform-specific config locations; a 404 on the UI — [CCR issues](https://github.com/musistudio/claude-code-router/issues?q=is%3Aissue+sort%3Areactions-%2B1-desc)
- Scale of backlog: 935 open issues on claude-code-router, 1.6k on Antigravity Manager — [CCR README](https://github.com/musistudio/claude-code-router)
- Antigravity Manager, Cursor bridge projects and ccproxy all describe compatibility problems after client or SDK updates. copilot-api also warns that upstream changes can break the integration.
- Cursor base-URL override: a developer write-up says requests go through Cursor's cloud, so a localhost URL is unreachable and the local proxy log stays silent (single blog source, not official); forum threads report the toggle reverting or re-enabling itself, the override applying to all models, wrong endpoint format, and provider-specific breakage — [forum: toggle](https://forum.cursor.com/t/override-openai-base-url-toggle-switch-turn-on-automatically-after-few-seconds-no-matter-how-many-times-i-turn-off/144215.md); [forum: not working](https://forum.cursor.com/t/override-openai-base-url-not-working/168323); [forum: OpenRouter](https://forum.cursor.com/t/override-openai-base-url-breaks-requests-when-pointing-to-openrouter/142520)
- Side effects of custom-provider config on the client: VibeProxy notes an explicit Codex provider breaks ChatGPT-native features such as Quick Chat; LiteLLM notes Claude Code disables tool search behind a non-first-party base URL unless `ENABLE_TOOL_SEARCH=true` — [VibeProxy](https://github.com/automazeio/vibeproxy); [LiteLLM tutorial](https://docs.litellm.ai/docs/tutorials/claude_responses_api)
- OAuth flow fragility: Antigravity Manager's callback port is one-time and fails with "connection refused" if the app closes mid-flow

### Inferences
- Error translation is the biggest opportunity: users cannot tell "upstream rate limit" from "no credential available" from "bridge bug"; a bridge that classifies each failure (auth / quota / unsupported parameter / upstream timeout / client-version mismatch) and proposes one action would address most of the top threads.
- A client-version compatibility check (detected Cursor / Claude Code version versus versions the bridge or patch was verified against, with a warning and safe refusal to patch unknown builds) answers the "broke after update" theme.
- Documenting which client features are lost when a custom endpoint is configured (Codex Quick Chat, Claude Code tool search, Cursor Tab/title generation) and setting compensating flags automatically where they exist would pre-empt support questions.

### Gaps
- Issue ranking on claude-code-router's page did not expose reaction counts; ordering is as displayed and could not be independently confirmed.
- No forum sentiment (linux.do, V2EX, Reddit, HN) was retrieved; complaint evidence here is GitHub and the Cursor forum only.
- Issue trackers for ProxyPal, Quotio, VibeProxy and EasyCLI were not read.

## Q7. Deduplicated feature ideas for a desktop app that hosts local bridges (synthesis of Q0–Q6)

### Takeaway
The highest-leverage borrowings are observability (persistent per-request log with resolved model, latency, tokens, cost and fallback marker), typed fallback routing with a model capability table, and failure classification with a stream watchdog; most security items are already present in Bob AI Helper, with scoped expiring client keys as the main addition.

### Cited Findings
Each idea lists the tool(s) it was seen in; sources are the same pages cited in the sections above.

Routing
1. Model alias/mapping table per client, including regex or prefix rewrite and control over which models appear in the client's picker — Antigravity Manager, claude-code-router v3, cursor-byok, LiteLLM
2. Ordered fallback chains with separate chains per error class (context overflow, service unavailability) and a cap on chain length — [LiteLLM reliability docs](https://docs.litellm.ai/docs/proxy/reliability)
3. Cooldown: take a failing key/model out of rotation after N failures for T seconds; per-error retry counts; per-attempt timeouts — [LiteLLM reliability docs](https://docs.litellm.ai/docs/proxy/reliability)
4. Pre-call check that routes by prompt size against the model's input limit, and filters non-vision models for image requests — [LiteLLM reliability docs](https://docs.litellm.ai/docs/proxy/reliability)
5. Background/auxiliary request downgrade to a cheaper model
6. Condition-based rules on request headers/body instead of fixed scenario slots — [claude-code-router](https://github.com/musistudio/claude-code-router)
7. Load distribution across a provider's authorized API capacity, with visible quotas and health.
8. Request pacing with queue-instead-of-error option

Protocol conversion
9. Endpoint protocol probing and model discovery when a provider is added — [claude-code-router](https://github.com/musistudio/claude-code-router)
10. Per-model capability table that strips or rewrites unsupported reasoning/thinking fields, with per-adapter reasoning effort, thinking budget and max output tokens — [CCR issues](https://github.com/musistudio/claude-code-router/issues?q=is%3Aissue+sort%3Areactions-%2B1-desc)
11. Stream correctness guarantees: terminal event always sent, truncation reason preserved, nested tool schemas normalised, hang prevention
12. Local `count_tokens` endpoint for Anthropic-format clients

Observability
13. Persistent request log showing resolved provider/model/key, status, latency, tokens, estimated cost, tool calls — [claude-code-router](https://github.com/musistudio/claude-code-router); [ProxyPal](https://raw.githubusercontent.com/heyhuynhgiabuu/proxypal/main/README.md)
14. Usage dashboard with per-model totals, success rate and a multi-day chart, stored locally and surviving upgrades — [CLIProxyAPI issues](https://github.com/router-for-me/CLIProxyAPI/issues?q=is%3Aissue+sort%3Acomments-desc)
15. "Served by fallback" marker with the original model recorded — [LiteLLM reliability docs](https://docs.litellm.ai/docs/proxy/reliability)
16. Debug tools: redacted request comparisons and diagnostic exports for protocol mismatches.
17. Balance/quota indicator in tray plus a Claude Code status-line integration — [Quotio](https://raw.githubusercontent.com/nguyenphutrong/quotio/master/README.md); [CLIProxyAPI README](https://github.com/router-for-me/CLIProxyAPI)

GUI/UX
18. Tray icon reflecting bridge state with one-click start/stop — [VibeProxy](https://github.com/automazeio/vibeproxy)
19. Detect installed clients and configure them while preserving user settings; one-click sync — [Quotio](https://raw.githubusercontent.com/nguyenphutrong/quotio/master/README.md); [ProxyPal](https://raw.githubusercontent.com/heyhuynhgiabuu/proxypal/main/README.md)
20. Session-scoped launch: generate/copy a launch command or start the client with env vars without touching global config — [claude-code-router](https://github.com/musistudio/claude-code-router)
21. Hot reload of routing/provider changes without restarting the bridge — [VibeProxy](https://github.com/automazeio/vibeproxy)
22. Crash-safe restore of client patches/settings on next launch; clear "quit the client first" guard
23. Per-provider connectivity test button in the provider list — [claude-code-router](https://github.com/musistudio/claude-code-router)
24. Update handling with opt-in background download and rollback — [EasyCLI](https://github.com/router-for-me/EasyCLI); [CLIProxyAPI README](https://github.com/router-for-me/CLIProxyAPI)
25. Notifications for quota/balance thresholds — [Quotio](https://raw.githubusercontent.com/nguyenphutrong/quotio/master/README.md)
26. Show when an env var or external file overrides a UI setting

Security
27. Scoped local client keys with expiry and local request/token limits — [claude-code-router](https://github.com/musistudio/claude-code-router); [LiteLLM tutorial](https://docs.litellm.ai/docs/tutorials/claude_responses_api)
28. Loopback-only by default; LAN exposure as an explicit, labelled toggle — [VibeProxy](https://github.com/automazeio/vibeproxy)
29. Optional per-request or per-tool-action manual approval mode
30. Fail closed: never forward a placeholder credential upstream when the real one is unavailable

Complaint-driven
31. Classified error diagnostics with one suggested action per class — [CLIProxyAPI issues](https://github.com/router-for-me/CLIProxyAPI/issues?q=is%3Aissue+sort%3Acomments-desc)
32. Client-version compatibility check before patching, with verified-version list
33. Disclose and compensate for client features lost behind a custom endpoint (e.g. set `ENABLE_TOOL_SEARCH=true` for Claude Code; note Codex Quick Chat and Cursor Tab/title generation limits) — [LiteLLM tutorial](https://docs.litellm.ai/docs/tutorials/claude_responses_api); [VibeProxy](https://github.com/automazeio/vibeproxy)

### Inferences
- Suggested priority for Bob AI Helper given what it already has: 13/14/15 (log + stats), 31 (error classification), 11 (stream watchdog), 10 (capability table), 2/3 (typed fallback + cooldown), 32 (version check), 27 (scoped keys), 20 (session-scoped launch).
- Items 28, 22 and parts of 19 appear to be already covered by the app's existing design (localhost bridges, reversible patch, field-preserving config writers) and mostly need to be surfaced in the UI as trust signals.
- Items 16 and 13 need a redaction policy for keys and prompt content before shipping, since none of the surveyed tools documents one.

### Gaps
- Priorities above are judgement, not measured demand; no usage or survey data backs the ordering.
- Whether Claude Code honours `ENABLE_TOOL_SEARCH` behind every relay depends on the relay supporting the underlying beta; only LiteLLM's documentation was checked.
