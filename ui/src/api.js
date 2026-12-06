const ROUTE_TO_CMD = {
  "/api/sysinfo": "sysinfo",
  "/api/sysstats": "sys_stats",
  "/api/apps": "installed_apps",
  "/api/recent": "recent_files",
  "/api/fs/list": "fs_list",
  "/api/fs/mkdir": "fs_mkdir",
  "/api/fs/newfile": "fs_newfile",
  "/api/fs/rename": "fs_rename",
  "/api/fs/copy": "fs_copy",
  "/api/fs/move": "fs_move",
  "/api/fs/delete": "fs_delete",
  "/api/fs/copy-many": "fs_copy_many",
  "/api/fs/move-many": "fs_move_many",
  "/api/fs/delete-many": "fs_delete_many",
  "/api/copy-text": "copy_text",
  "/api/input/mods": "input_mods",
  "/api/input/poll": "poll_events",
  "/api/input/layout": "set_explorer_layout",
  "/api/shell/context": "context_verbs",
  "/api/shell/exec-verb": "exec_verb",
  "/api/launch": "launch",
};

export function apiPost(endpoint, body) {
  const cmd = ROUTE_TO_CMD[endpoint] || endpoint;
  return Ract.invoke(cmd, body || {});
}

export function getInputMods() {
  return Ract.invoke("input_mods", {});
}

export function pollNativeEvents() {
  return Ract.invoke("poll_events", {});
}

export const THEMES = [
  { name: "Windows Light Bloom", color: "#263039", cardBg: "#dbeafe", winBg: "#ffffff", pill: "#0078d4" },
  { name: "Windows Dark Bloom", color: "#0f2744", cardBg: "#0f172a", winBg: "#1e293b", pill: "#0284c7" },
  { name: "Glow", color: "#1b1f24", cardBg: "#cbd5e1", winBg: "#f8fafc", pill: "#258292" },
  { name: "Captured Motion", color: "#1d3b2f", cardBg: "#e2e8f0", winBg: "#ffffff", pill: "#0ea5e9" },
  { name: "Sunrise", color: "#321f3d", cardBg: "#2e1065", winBg: "#4c1d95", pill: "#a855f7" },
  { name: "Flow", color: "#144e70", cardBg: "#18181b", winBg: "#27272a", pill: "#dc2626" },
];

export function fmtSize(sz) {
  if (!sz) return "";
  if (sz < 1024) return sz + " B";
  if (sz < 1024 * 1024) return Math.ceil(sz / 1024) + " KB";
  if (sz < 1024 * 1024 * 1024) return (sz / (1024 * 1024)).toFixed(1) + " MB";
  return (sz / (1024 * 1024 * 1024)).toFixed(2) + " GB";
}

export function fmtDriveCap(freeGB, totalGB, isPt) {
  const fmtUnit = (gb) => {
    if (gb >= 1024) {
      const tb = (gb / 1024).toFixed(2);
      return (isPt ? tb.replace(".", ",") : tb) + " TB";
    }
    const v = gb >= 100 ? Math.round(gb).toString() : gb.toFixed(1);
    return (isPt ? v.replace(".", ",") : v) + " GB";
  };
  return isPt
    ? fmtUnit(freeGB) + " livre(s) de " + fmtUnit(totalGB)
    : fmtUnit(freeGB) + " free of " + fmtUnit(totalGB);
}

export function fmtDate(sec) {
  if (!sec) return "";
  const d = new Date(sec * 1000);
  const pad = (n) => (n < 10 ? "0" + n : "" + n);
  return pad(d.getDate()) + "/" + pad(d.getMonth() + 1) + "/" + d.getFullYear() + " " + pad(d.getHours()) + ":" + pad(d.getMinutes());
}

export function fmtRelTime(sec, isPt) {
  if (!sec) return isPt ? "Adicionados recentemente" : "Recently added";
  const diff = Math.max(0, Math.floor(Date.now() / 1000) - sec);
  if (diff < 60) return isPt ? "Agora" : "Just now";
  if (diff < 3600) {
    const m = Math.floor(diff / 60);
    return isPt ? m + "m atr\u00e1s" : m + "m ago";
  }
  if (diff < 86400) {
    const h = Math.floor(diff / 3600);
    return isPt ? h + "h atr\u00e1s" : h + "h ago";
  }
  const d = Math.floor(diff / 86400);
  return d <= 7 ? (isPt ? d + "d atr\u00e1s" : d + "d ago") : (isPt ? "Adicionados recentemente" : "Recently added");
}
