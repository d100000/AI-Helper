---
name: ai-helper-macos-release
description: AI Helper 项目默认打包技能。用户每次提到「打包」、要求出包或发布新版时都必须使用。默认新增版本，只打包 Apple 芯片 Mac，推送到 d100000/AI-Helper，将安装包、更新文件和中文说明一起发布为 GitHub Latest，并核验在线升级。
---

# AI Helper 打包与发布

## 判断本次操作

用户要求「打包」即要求完成下述全流程，无需再问是否推送或设为最新版。每次提到打包都加载本技能。只问流程、检查状态或修改规则时只完成相应任务。尊重用户明确的仅本地、不要发布、暂停或取消等要求。追加说明、重试和中断恢复先查询现有进度，避免为同一请求重复发版。

## 准备版本

1. 读项目交付规则、`docs/EDIT_LOG.md` 最近的编辑与上传记录、`scripts/package-macos.sh` 和上一版说明。核实 Git 远端、当前发布分支、工作区、GitHub 正式版、草稿、标签及 Latest 均指向预期仓库 `d100000/AI-Helper`。保留他人和未完成的改动，必要时用隔离工作树。只提交本次 Mac 客户端及相关文档、发布工具。
2. 按数字比较 `vX.Y.Z-macos.N`。基础版本不变时用下一个未占用的修订号，新基础版本从 1 开始。核对 package.json、Tauri、Cargo 和锁文件中的基础版本与标签一致。新版本必须高于已发布的 Mac 版。发布前再查一次远端，禁止覆盖旧标签、附件或历史 Release。
3. 在 `docs/releases/<标签>.md` 写具体的用户可见改动、适用范围和升级方法。下载链接前醒目写明 **仅支持 Apple 芯片的 Mac。自本版起不再为 Intel（英特尔）Mac 提供安装包及更新。** 链接指向该版本的 DMG。用项目的 edit-log 规则记录改动与验证。

## 只构建 Apple 芯片 Mac 版

- 准备好 Developer ID 签名、Apple 公证及匹配项目公钥的更新签名。使用本机安全配置，禁止把密钥写入仓库或输出。正式版不可降级为未签名包。
- 在待发布快照中检查类型、前端和分组测试、Rust 格式、单测和 Clippy，验证相关界面。始终限定目标 `aarch64-apple-darwin`。不运行通用发布命令、多架构测试、Windows 或 Intel 构建。不要修改其他平台或发布流水线。
- 在仓库根目录设置本次 `TAG` 和脚本要求的签名、公证环境后执行下面的命令。发布提交与实际构建输入必须一致。

```bash
export AI_HELPER_RELEASE_TAG="$TAG" AI_HELPER_MACOS_DISTRIBUTION=developer-id
export TAURI_ENV_TARGET_TRIPLE=aarch64-apple-darwin CARGO_BUILD_TARGET=aarch64-apple-darwin
bash scripts/package-macos.sh "$TAG" aarch64-apple-darwin
python3 .agents/skills/ai-helper-macos-release/scripts/verify_release.py "$TAG"
```

- 用 `lipo`、`codesign`、`stapler` 和 `spctl` 分别检查只读挂载的 DMG 及解压的更新应用。确认两份应用一致、仅 arm64、内嵌标签正确、Bundle ID 为 `com.aihelper.app`。检查打包脚本的签名验证结果及仅含 `darwin-aarch64` 的清单。

## 推送、发布和验收

1. 将通过检查的提交正常推送至目标仓库对应分支。仅用本版 Mac 标签，禁止强推或启动通用发布流水线。用 `gh release create` 指定仓库、`--target` 完整提交、`--draft`、标题、`--notes-file` 和下列五个明确文件，不使用通配上传。
   - `AI-Helper-<标签>-macOS-aarch64.dmg`
   - `AI-Helper-<标签>-macOS-aarch64.app.tar.gz`
   - `latest.json`、`latest.json.sig`、`SHA256SUMS.txt`
2. 在同一发布提交上运行上面的验证脚本并追加 `--draft-id <数字编号>`，核对草稿、说明及五个摘要。发布前确认目标提交和上次 Latest 未被其他人变更。将已核对的草稿一次性公开，设为正式版和 Latest。若请求超时，先查 GitHub 实际状态，再决定是否续传或重试。
3. 验证脚本追加 `--latest`，核对线上标签、Latest、说明和附件，匿名回下载比对。另查公开 Release 页面与下载链接顺序、公开更新清单及上一版实际更新模块的联网发现与验签，不执行安装。核查是否有重复发布任务，避免覆盖已验证的文件。仅处理确认属于本次标签和提交的重复任务。
4. 在上传日志追加推送、标签、发布和验证结果。回复版本号、公开 Release 和 DMG 链接、关键验证及未完成事项。未通过验证时明确说明实际进度，避免把草稿或本地产物当作已发布。
