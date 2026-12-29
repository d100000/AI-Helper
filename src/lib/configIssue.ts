import { isAppleSiliconMacBuild } from "./platform";

export const supportsConfigHelp = isAppleSiliconMacBuild;

export type ConfigIssue = "access" | "readOnly" | "busy" | "loginItems" | "keychain" | "appManagement"
  | "install" | "launchAgents" | "helperDirectory" | "format" | "write" | "other";

// 只保留固定文案和可验证的诊断字段。原始异常可能含有完整配置、用户名和密钥。
export class LocalConfigError extends Error {
  constructor(readonly issue: ConfigIssue, message: string, readonly detail = "") {
    super(message);
  }
}

function systemDetail(raw: string, rollbackFailed: boolean): string {
  const parts: string[] = [];
  const os = /\bos error (-?\d{1,10})\b/i.exec(raw);
  const code = /\b(EACCES|EPERM|EROFS|EBUSY|ENOENT|ENOSPC|EISDIR|ENOTDIR|Permission denied|Operation not permitted|Access (?:is )?denied|Read-only file system)\b/i.exec(raw);
  const pos = /(?:第\s*|line\s+)(\d{1,8})(?:\s*行[，,]\s*第\s*|[,: ]+column\s+)(\d{1,8})/i.exec(raw);
  const task = /launchctl (getenv|setenv|unsetenv)，(退出码 -?\d{1,10}|进程异常终止|返回值不是有效的 UTF-8|写入后回读不一致)/.exec(raw);
  if (pos) parts.push(`第 ${pos[1]} 行，第 ${pos[2]} 列`);
  if (task) parts.push(task[0]);
  if (code) parts.push(code[1]);
  if (os) parts.push(`系统错误 ${os[1]}`);
  if (rollbackFailed || /回滚未完成/.test(raw)) {
    parts.push("回滚未完成，请先检查本地文件和环境变量");
  }
  return parts.join(" · ");
}

function formatReason(raw: string): string {
  if (/Claude 配置/.test(raw)) return "Claude Code 的 settings.json 不是有效的配置对象";
  if (/WorkBuddy 配置/.test(raw)) return "WorkBuddy 的 models.json 格式有误或不受支持";
  if (/JSON 解析错误/.test(raw)) return "配置文件的 JSON 格式有误";
  if (/不是有效的 YAML/.test(raw)) return "配置文件的 YAML 格式有误";
  if (/不是 UTF-8/.test(raw)) return "Codex 配置文件不是 UTF-8 编码";
  if (/query_params/.test(raw)) return "当前配置的 query_params 参数有冲突，已停止切换节点";
  if (/profile 使用其他 provider/.test(raw)) return "当前 profile 使用了其他 provider，请先切换到 custom";
  if (/profile 覆盖了模型/.test(raw)) return "当前 profile 覆盖了所选模型，请先切换 profile";
  if (/profile/.test(raw)) return "无法确认 Codex 当前选中的 profile，请检查对应配置表";
  if (/env_key/.test(raw)) return "Codex 的 env_key 无效，请检查环境变量名称";
  if (/provider/.test(raw)) return "Codex 的 provider 配置缺失或格式无效";
  if (/未能在同一配置中绑定/.test(raw)) return "无法将 Codex 服务地址与密钥绑定到同一份配置";
  return "无法解析 config.toml，已停止写入以保留原有设置";
}

/** 仅用于本地读写。账号、模型请求、端口监听错误不参与文件权限判断。 */
export function configIssue(error: unknown, patchingCursor = false): LocalConfigError | undefined {
  if (error instanceof LocalConfigError) return error;
  if (!supportsConfigHelp) return;
  const original = String(error);
  const raw = original.split(/；且回滚过程中发生错误|；撤销未提交的恢复基线失败/, 1)[0];
  const reason = (issue: ConfigIssue, message: string) => new LocalConfigError(issue, message, systemDetail(raw, raw !== original));
  if (/HTTP\s*(?:401|402|403)\b|分组权限|账号权限|本地连接服务未能启动|端口|address already in use/i.test(raw)) return;
  if (/凭据来源|密钥尚未获准|受管 Key 不得发往/.test(raw)) {
    return reason("other", "无法确认密钥可用于当前节点，请检查密钥来源和服务地址");
  }
  if (/TOML 解析错误|JSON 解析错误|不是有效的 YAML|现有 (?:Codex|Claude) 配置损坏|Claude 配置.*不是 JSON 对象|WorkBuddy 配置(?:不是 UTF-8|文件内容损坏)/.test(raw)) {
    return reason("format", formatReason(raw));
  }
  if (/恢复基线损坏/.test(raw)) return reason("other", "AI Helper 的恢复记录已损坏，为保护原有配置已停止写入");
  if (/配置恢复正在执行|配置清除期间/.test(raw)) return reason("other", "正在恢复或清除配置，请等操作完成后重试");
  if (/登录已失效|请先登录|登录会话已变更/.test(raw)) return reason("other", "登录会话已失效，请重新登录 Bob API");
  if (/拒绝写入符号链接|非普通文件/.test(raw)) return reason("other", "目标是链接或非普通文件，为保护原文件已停止写入");
  if (/配置已被其他程序修改|没有可撤销的配置/.test(raw)) return reason("other", "配置或备份已变化，为保护现有设置已停止操作。请重新检测。");
  if (/Claude App 由组织管理/.test(raw)) return reason("other", "Claude App 由组织管理，请联系管理员修改网关配置");
  if (/Claude App 的配置库格式有误/.test(raw)) return reason("other", "请在 Claude App 中检查第三方推理配置，原设置已保留");
  if (/Claude App 的网关地址/.test(raw)) return reason("other", "请检查 Claude App 的网关地址、密钥和模型");
  if (/应用程序文件夹，再配置 Claude App/.test(raw)) return reason("install", "请先将 AI Helper 拖入应用程序文件夹，再配置 Claude App");
  if (/系统隔离位置|AppTranslocation/.test(raw)) return reason("install", "AI Helper 正从系统隔离位置运行，无法设置登录项");
  if (/挂载卷运行/.test(raw)) return reason("install", "AI Helper 正从挂载卷运行，无法设置登录项");
  if (/拖入应用程序文件夹/.test(raw)) return reason("install", "当前运行位置不支持配置 ChatGPT 登录项");
  if (/登录任务名称均被占用/.test(raw)) return reason("other", "两个登录任务名称都已被占用，未覆盖已有登录项");
  if (/登录项文件(?:读取|写入)权限不足|Library\/LaunchAgents\/com\.aihelper\.app.*\.plist/.test(raw)) {
    return reason("launchAgents", "AI Helper 无法读写 macOS 登录项文件");
  }
  if (/AI Helper 登录凭据引用(?:读取|写入)权限不足|\.ai-helper\/(?:reset_state\.json|chatgpt-login\.ref)/.test(raw)) {
    return reason("helperDirectory", "无法读写 AI Helper 的恢复记录或登录凭据引用文件");
  }
  if (/钥匙串|keychain/i.test(raw)) return reason("keychain", "无法访问或验证登录钥匙串中的凭据");
  if (/登录项权限|图形会话环境变量/.test(raw)) return reason("loginItems", "无法更新 macOS 登录会话的环境变量");
  if (/database is locked|sharing violation|being used by another process|resource busy|\bEBUSY\b|文件.{0,12}(?:占用|锁定)|另一个程序正在使用|Cursor 进程清理超时|DeepSeek Harness 正在写入/i.test(raw)) return reason("busy", "配置文件正在使用中，请退出相关客户端后重试");
  if (/只读|read[- ]?only|\bEROFS\b/i.test(raw)) return reason("readOnly", "配置文件或所在位置为只读");
  const denied = /权限不足|不可写|无(?:写入?|读取|读写|访问)?权限|无权(?:访问|读取|写入)|没有.{0,8}权限|拒绝访问|访问被拒|permission denied|access (?:is )?denied|operation not permitted|\b(?:EACCES|EPERM)\b/i.test(raw)
    || /os error (?:1|13)\b/i.test(raw);
  if (denied) {
    if (patchingCursor && !/state\.vscdb|状态库|Cursor 设置/.test(raw)) return reason("appManagement", "没有权限修改 Cursor 应用内的文件");
    return reason("access", "AI Helper 没有权限访问配置文件或所在文件夹");
  }
  if (/no space left|disk full|ENOSPC|磁盘空间不足/i.test(raw)) return reason("other", "磁盘空间不足，请释放空间后重试");
  if (/no such file|not found|ENOENT|找不到指定的文件|未找到 DeepSeek Harness 桌面版配置档案/i.test(raw)) {
    return reason("other", "找不到所需的本地文件，请先启动一次客户端再试");
  }
  if (/配置回读校验失败|写后验证失败|实际生效的节点|写入期间被修改|已被其他程序修改/.test(raw)) {
    return reason("other", "保存后读取的配置与预期不一致，请检查是否有其他程序同时修改配置");
  }
  if (/os error -?\d+/i.test(raw)) return reason("other", "操作系统未能完成文件读写");
}
