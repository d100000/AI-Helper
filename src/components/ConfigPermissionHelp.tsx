import { useRef, useState } from "react";
import { ArrowUpRight, Check, Copy, FolderOpen, Loader2 } from "lucide-react";
import { openSystemUri } from "../lib/api";
import type { ConfigIssue } from "../lib/configIssue";
import { PRODUCT_NAMES } from "../lib/groupSetup";
import type { QuickTarget } from "../lib/quickConfig";

const locations = {
  chatgpt: [".codex/config.toml", "mac_reveal_codex"],
  claude: [".claude/settings.json", "mac_reveal_claude"],
  workbuddy: [".workbuddy/models.json", "mac_reveal_workbuddy"],
  acciowork: [".ai-helper/accio_config.json", "mac_reveal_accio"],
  cursor: [".ai-helper/cursor_config.json", "mac_reveal_cursor"],
  dsh: [".dsh/profiles/desktop/cordis.patch.yml", "mac_reveal_dsh"],
} as const satisfies Record<QuickTarget, readonly [string, string]>;

type Destination = typeof locations[QuickTarget][1] | "mac_files_folders" | "mac_login_items"
  | "mac_app_management" | "mac_keychain_access" | "mac_applications" | "mac_launch_agents" | "mac_helper_directory";

interface HelpProps {
  target: QuickTarget;
  issue?: ConfigIssue;
  message: string;
  detail: string;
}

export function ConfigPermissionHelp({ target, issue, message, detail }: HelpProps) {
  const [opening, setOpening] = useState<Destination | null>(null);
  const [failure, setFailure] = useState("");
  const [copy, setCopy] = useState<"idle" | "copied" | "failed">("idle");
  const pending = useRef(false);
  const [relative, reveal] = locations[target];
  const path = "~/" + relative;
  const folder = path.slice(0, path.lastIndexOf("/"));
  const directory = issue === "launchAgents" ? "~/Library/LaunchAgents"
    : issue === "helperDirectory" ? "~/.ai-helper" : "";
  const showPath = issue === "access" || issue === "readOnly" || issue === "format" || issue === "write";
  const report = [
    `AI Helper · macOS · ${PRODUCT_NAMES[target]}`,
    `失败步骤  ${detail}`, message, showPath && `默认位置  ${path}`, directory && `相关目录  ${directory}`,
  ].filter(Boolean).join("\n");

  async function copyError() {
    try {
      await navigator.clipboard.writeText(report);
      setCopy("copied");
    } catch {
      setCopy("failed");
    }
  }

  async function open(destination: Destination) {
    if (pending.current) return;
    pending.current = true;
    setOpening(destination);
    setFailure("");
    try {
      await openSystemUri(destination);
    } catch {
      const manualPath = destination === "mac_applications" ? "/Applications" : destination === reveal ? folder : directory;
      setFailure(manualPath
        ? `未能定位文件。请在访达中按 ⇧⌘G，输入 ${manualPath}。`
        : destination === "mac_keychain_access"
          ? "未能打开“钥匙串访问”。请用聚焦搜索它的名称。"
          : "未能自动打开，请按上面的路径手动进入系统设置。");
    } finally {
      pending.current = false;
      setOpening(null);
    }
  }

  function action(id: Destination, label: string) {
    const Icon = opening === id ? Loader2 : id === reveal ? FolderOpen : ArrowUpRight;
    return (
      <button type="button" disabled={opening !== null} onClick={() => void open(id)}
        className="inline-flex min-h-8 items-center gap-1 rounded-lg border border-slate-200 bg-white px-1.5 text-xs font-medium text-slate-800 hover:bg-slate-50 focus-visible:ring-2 focus-visible:ring-blue-500 disabled:opacity-60 sm:gap-1.5 sm:px-2.5 dark:border-white/15 dark:bg-white/[.07] dark:text-neutral-100 dark:hover:bg-white/[.12]">
        <Icon size={14} aria-hidden="true" className={opening === id ? "animate-spin" : ""} />
        {label}
      </button>
    );
  }

  function instructions() {
    switch (issue) {
      case undefined:
      case "other":
      case "busy":
        return null;
      case "install":
        return <>
          <p>退出 AI Helper，将它拖入“应用程序”文件夹。如果使用了 DMG，请推出镜像，再从“应用程序”打开 AI Helper 重新配置。</p>
          {action("mac_applications", "打开应用程序文件夹")}
        </>;
      case "launchAgents":
      case "helperDirectory":
        return <>
          <p>在访达中选中 {directory}，按 ⌘I，在“共享与权限”中确认你的账户可以“读与写”。</p>
          {action(issue === "launchAgents" ? "mac_launch_agents" : "mac_helper_directory", "在访达中显示")}
        </>;
      case "keychain":
        return <>
          <p>在“钥匙串访问”中解锁“登录”钥匙串。重试时，确认系统提示来自 AI Helper 后点“允许”。</p>
          {action("mac_keychain_access", "打开钥匙串访问")}
        </>;
      case "loginItems":
        return <>
          <p>前往“系统设置 → 通用 → 登录项与扩展”。如果 AI Helper 的后台活动已关闭，请打开后重试。</p>
          {action("mac_login_items", "打开登录项与扩展")}
        </>;
      case "appManagement":
        return <>
          <p>退出 Cursor，前往“系统设置 → 隐私与安全性 → App 管理”，允许 AI Helper 更新 Cursor 的接入设置。</p>
          {action("mac_app_management", "打开 App 管理")}
        </>;
      case "format":
        return <>
          <p>请先备份并检查配置文件的格式{target === "chatgpt" && "、当前 profile 和 provider 设置"}，修正后重试。</p>
          {action(reveal, "在访达中显示")}
        </>;
      default:
        return <>
          <p>在访达中选中文件或文件夹，按 ⌘I，确认“共享与权限”中你的账户可以“读与写”。</p>
          {issue !== "readOnly" && <p>若系统拦截了访问，在“系统设置 → 隐私与安全性 → 文件与文件夹”中，为 AI Helper 打开对应位置的开关。</p>}
          <div className="flex flex-wrap gap-2">
            {action(reveal, "在访达中显示")}
            {issue !== "readOnly" && action("mac_files_folders", "打开文件与文件夹设置")}
          </div>
        </>;
    }
  }

  const guide = instructions();
  const content = guide && (
    <div className="mt-2 space-y-2 break-words text-[13px] leading-5 text-slate-600 dark:text-neutral-300">
      {guide}
      {failure && <p role="alert" className="select-text text-amber-700 dark:text-amber-400">{failure}</p>}
    </div>
  );
  return (
    <div className="mt-2 select-text text-xs leading-5 text-slate-500 dark:text-neutral-400">
      <div className="flex flex-wrap items-baseline justify-between gap-x-2">
        <span>失败步骤　{detail}</span>
        <button type="button" className="inline-flex items-center gap-1 rounded text-blue-600 hover:underline focus-visible:ring-2 focus-visible:ring-blue-500 dark:text-blue-400"
          onClick={() => void copyError()}>
          {copy === "copied" ? <Check size={13} /> : <Copy size={13} />}
          {copy === "copied" ? "已复制" : "复制错误"}
        </button>
      </div>
      {showPath && <p className="break-all">默认位置　<code>{path}</code></p>}
      {copy === "failed" && <p role="alert">复制失败，请选中上面的错误信息手动复制。</p>}
      {issue === "write" ? (
        <details className="mt-1.5">
          <summary className="cursor-pointer text-[13px] font-medium text-blue-600 dark:text-blue-400">如何检查文件权限？</summary>
          {content}
        </details>
      ) : content}
    </div>
  );
}
