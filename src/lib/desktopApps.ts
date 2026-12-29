import { toast } from "sonner";
import { openDesktopApp, openUrl, type DesktopClient } from "./api";
import { isAppleSiliconMacBuild } from "./platform";

export function desktopClient(target: string | undefined): DesktopClient | undefined {
  if (!isAppleSiliconMacBuild) return;
  if (target === "claude") return "claude";
  if (target === "chatgpt" || target === "codex") return "chatgpt";
}

export const desktopName = (client: DesktopClient) => client === "claude" ? "Claude App" : "Codex";

export async function downloadDesktopApp(client: DesktopClient) {
  const url = client === "claude" ? "https://claude.com/download" : "https://chatgpt.com/download/";
  if (!await openUrl(url).catch(() => false)) {
    toast.error("没能打开浏览器", { description: `请手动访问 ${url}` });
  }
}

export type DesktopNotice = { kind: "missing" | "failed" | "restart_needed"; message: string };

/** Launch failure is independent of saving. Never retry a write or fall back to a CLI. */
export async function showDesktopApp(client: DesktopClient, current: () => boolean, afterSave = false): Promise<DesktopNotice | undefined> {
  if (!current()) return;
  const name = desktopName(client);
  const prefix = afterSave ? "配置已保存，" : "";
  let outcome;
  try {
    outcome = await openDesktopApp(client);
  } catch {
    outcome = "failed" as const;
  }
  if (!current()) return;
  switch (outcome) {
    case "opened":
    case "activated":
      toast.success(prefix + (outcome === "opened" ? `已打开 ${name}` : `已切回 ${name}`));
      return;
    case "restart_needed": {
      const message = `已切回 ${name}。请在保存工作后退出并重新打开，新配置才会生效。`;
      toast.warning(message);
      return { kind: outcome, message };
    }
    case "missing": {
      const message = `${prefix}未找到 ${name}。请先安装桌面版。`;
      toast.warning(message);
      return { kind: outcome, message };
    }
    default: {
      const message = `${prefix}${name} 未能打开。请检查应用是否完整，稍后重试。`;
      toast.error(message);
      return { kind: "failed", message };
    }
  }
}
