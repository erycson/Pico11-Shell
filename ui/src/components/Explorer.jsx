import { apiPost, fmtDate, fmtDriveCap, fmtSize, pollNativeEvents } from "../api";
import { getStr, isPtLang } from "../i18n";
import { SVG } from "../icons";
import { WindowControls, WinIcon } from "./Common";

function fmtGbSingle(gb, isPt) {
  const num = (v, dec) => {
    const s = v.toFixed(dec);
    return isPt ? s.replace(".", ",") : s;
  };
  if (gb >= 1024) return num(gb / 1024, 2) + " TB";
  if (gb >= 100) return Math.round(gb) + " GB";
  return num(gb, 1) + " GB";
}

function dispItemName(name) {
  if (!name) return "";
  const low = name.toLowerCase();
  if (low.endsWith(".lnk") || low.endsWith(".url")) {
    return name.slice(0, -4);
  }
  return name;
}

export function ExplorerWindow({ sys, onClose }) {
  const t = getStr(sys);
  const pt = isPtLang(sys);
  const prof = sys.profile || "C:\\Users\\Administrator";
  const userName = sys.user || "User";
  const initPath = globalThis.__PICO_EXP_PATH__ || "THISPC";
  const initView = globalThis.__PICO_EXP_VIEW__ || "";
  const initDetails = Boolean(globalThis.__PICO_EXP_DETAILS__);
  const initMenu = globalThis.__PICO_EXP_MENU__ || "";
  const initSelDrive = globalThis.__PICO_EXP_SEL_DRIVE__ || "";
  const initCtxMode = globalThis.__PICO_EXP_CTX__ || "";

  const [tabs, setTabs] = React.useState([{ path: initPath, hist: [initPath], hIdx: 0 }]);
  const [activeTab, setActiveTab] = React.useState(0);
  const [entries, setEntries] = React.useState([]);
  const [iconMap, setIconMap] = React.useState({});
  const [selectedPaths, setSelectedPaths] = React.useState([]);
  const [anchorIdx, setAnchorIdx] = React.useState(-1);
  const [selectedDrive, setSelectedDrive] = React.useState(initSelDrive);
  const [search, setSearch] = React.useState("");
  const [sortBy, setSortBy] = React.useState("name");
  const [sortAsc, setSortAsc] = React.useState(true);
  const [showHidden, setShowHidden] = React.useState(false);
  const [showDetails, setShowDetails] = React.useState(initDetails);
  const [viewMode, setViewMode] = React.useState(initView || (initPath === "THISPC" ? "tiles" : "details"));
  const [menuOpen, setMenuOpen] = React.useState(initMenu);
  const [ctxMenu, setCtxMenu] = React.useState(null); // { x, y, kind, targetPath, item, drive, handler, dynItems }
  const [ctxSub, setCtxSub] = React.useState(""); // "view" | "sort" | "new" | ""
  const [clip, setClip] = React.useState(null); // { paths: string[], cut: boolean }
  const [renaming, setRenaming] = React.useState(false);
  const [renameText, setRenameText] = React.useState("");
  const [status, setStatus] = React.useState("");

  // Real Windows 11 Expandable Navigation Tree State
  const [thisPcOpen, setThisPcOpen] = React.useState(true);
  const [expandedDrives, setExpandedDrives] = React.useState({ "C:\\": false });
  const [driveSubfolders, setDriveSubfolders] = React.useState({});

  const lastDriveClickRef = React.useRef({ key: "", ts: 0 });
  const prevPathRef = React.useRef(initPath);

  const curTab = tabs[activeTab] || tabs[0];
  const icons = sys.icons || {};
  const folderSrc = icons.folder || icons.explorer || "";

  // Exact Explorer window origin inside viewport (for Win32 <-> Explorer coords)
  const winW = globalThis.__PICO_WIN_W__ || sys.screenW || 1180;
  const winH = globalThis.__PICO_WIN_H__ || sys.screenH || 860;
  const expOriginX = Math.round((winW - 1040) / 2);
  const expOriginY = Math.round((winH - 48 - 720) / 2);

  function openDynamicContextMenu(mx, my, kind, targetPath, itemObj, driveObj) {
    setCtxSub("");
    setMenuOpen("");
    // Show immediately with core items while dynamic Windows Registry shell verbs load (~2ms)
    setCtxMenu({
      x: mx,
      y: my,
      kind,
      targetPath,
      item: itemObj || null,
      drive: driveObj || null,
      handler: "",
      dynItems: [],
    });
    apiPost("/api/shell/context", { kind, path: targetPath })
      .then((res) => {
        if (!res) return;
        setCtxMenu((prev) =>
          prev && prev.targetPath === targetPath && prev.kind === kind
            ? { ...prev, handler: res.handler || "", dynItems: res.items || [] }
            : prev
        );
      })
      .catch(() => {});
  }

  function loadDriveChildren(drivePath) {
    apiPost("/api/fs/list", { path: drivePath, showHidden: false })
      .then((d) => {
        const dirs = ((d && d.entries) || [])
          .filter((e) => e.isDir)
          .sort((a, b) => a.name.toLowerCase().localeCompare(b.name.toLowerCase()))
          .slice(0, 14);
        setDriveSubfolders((prev) => ({ ...prev, [drivePath]: dirs }));
      })
      .catch(() => {});
  }

  function loadDir(p) {
    if (p === "HOME" || p === "THISPC") {
      setEntries([]);
      setIconMap({});
      return;
    }
    apiPost("/api/fs/list", { path: p, showHidden }).then((d) => {
      const list = (d && d.entries) || [];
      setIconMap((d && d.iconMap) || {});
      setEntries(list);
      if (initCtxMode === "file" && list.length > 0) {
        const cmdFile = list.find((x) => x.name.toLowerCase().endsWith(".cmd")) || list[list.length - 1];
        setSelectedPaths([cmdFile.full]);
        openDynamicContextMenu(430, 160, "file", cmdFile.full, cmdFile, null);
      } else if (initCtxMode === "bg") {
        openDynamicContextMenu(430, 150, "bg", p, null, null);
      }
      if (d && d.error) setStatus(d.error);
    });
  }

  React.useEffect(() => {
    loadDir(curTab.path);
  }, [curTab.path, activeTab, showHidden]);

  function navigate(nextPath, push = true) {
    setMenuOpen("");
    setCtxMenu(null);
    setCtxSub("");
    setRenaming(false);
    setSelectedPaths([]);
    setAnchorIdx(-1);
    setSelectedDrive("");
    setSearch("");
    setStatus("");
    if (nextPath === "THISPC" && viewMode === "details") setViewMode("tiles");
    else if (nextPath !== "THISPC" && nextPath !== "HOME" && viewMode === "tiles") setViewMode("details");
    setTabs((prev) =>
      prev.map((tItem, i) => {
        if (i !== activeTab) return tItem;
        if (!push) return { ...tItem, path: nextPath };
        const h = tItem.hist.slice(0, tItem.hIdx + 1).concat([nextPath]);
        return { path: nextPath, hist: h, hIdx: h.length - 1 };
      })
    );
  }

  function openInNewTab(targetPath) {
    setCtxMenu(null);
    setCtxSub("");
    setTabs((prev) => [...prev, { path: targetPath, hist: [targetPath], hIdx: 0 }]);
    setActiveTab(tabs.length);
  }

  const filtered = React.useMemo(() => {
    const q = search.trim().toLowerCase();
    const list = entries.filter((e) => !q || dispItemName(e.name).toLowerCase().includes(q));
    list.sort((a, b) => {
      if (a.isDir !== b.isDir) return a.isDir ? -1 : 1;
      let cmp = 0;
      if (sortBy === "size") cmp = a.size - b.size;
      else if (sortBy === "mtime") cmp = (a.mtime || 0) - (b.mtime || 0);
      else if (sortBy === "type") cmp = a.type.localeCompare(b.type);
      else cmp = dispItemName(a.name).toLowerCase().localeCompare(dispItemName(b.name).toLowerCase());
      return sortAsc ? cmp : -cmp;
    });
    return list;
  }, [entries, search, sortBy, sortAsc]);

  const canMod = curTab.path !== "HOME" && curTab.path !== "THISPC";
  const selectedItems = React.useMemo(
    () => filtered.filter((it) => selectedPaths.includes(it.full)),
    [filtered, selectedPaths]
  );
  const selItem = selectedItems.length === 1 ? selectedItems[0] : null;
  const drives = sys.drives || [];
  const selDriveObj = drives.find((d) => d.path === selectedDrive) || null;

  // Exact Windows 11 Command Bar enable/disable rules
  const canCutCopyDel = canMod && selectedItems.length > 0;
  const canPaste = canMod && clip && clip.paths && clip.paths.length > 0;
  const canRename = canMod && selectedItems.length === 1;
  const canShare = selectedItems.length > 0 || Boolean(selDriveObj);

  function tabLabel(p) {
    if (p === "HOME") return t.home;
    if (p === "THISPC") return t.thisPc;
    const matchDrv = drives.find((d) => d.path.toLowerCase() === p.toLowerCase());
    if (matchDrv) return matchDrv.label;
    const parts = p.replace(/\\+$/, "").split("\\");
    return parts[parts.length - 1] || p;
  }

  function breadcrumb(p) {
    if (p === "HOME") return t.home;
    if (p === "THISPC") return t.thisPc;
    return p.replace(/\\+$/, "").split("\\").join("   \u203a   ");
  }

  function toggleDriveExpand(dp) {
    const next = !expandedDrives[dp];
    setExpandedDrives((prev) => ({ ...prev, [dp]: next }));
    if (next && !driveSubfolders[dp]) {
      loadDriveChildren(dp);
    }
  }

  function doNew(kind) {
    setMenuOpen("");
    setCtxMenu(null);
    setCtxSub("");
    if (!canMod) return;
    const req =
      kind === "folder"
        ? apiPost("/api/fs/mkdir", { dir: curTab.path, name: pt ? "Nova pasta" : "New folder" })
        : apiPost("/api/fs/newfile", {
            dir: curTab.path,
            name: kind === "cmd" ? "Script.cmd" : "Novo Documento.txt",
            content: "",
          });
    req.then((r) => {
      setStatus((r && (r.msg || r.error)) || "");
      loadDir(curTab.path);
    });
  }

  function doCut(paths) {
    const list = paths && paths.length ? paths : selectedItems.map((x) => x.full);
    if (!list.length) return;
    setClip({ paths: list, cut: true });
    setCtxMenu(null);
    setStatus((pt ? "Recortado: " : "Cut: ") + list.length + " " + (list.length === 1 ? "item" : t.items));
  }

  function doCopy(paths) {
    const list = paths && paths.length ? paths : selectedItems.map((x) => x.full);
    if (!list.length) return;
    setClip({ paths: list, cut: false });
    setCtxMenu(null);
    setStatus((pt ? "Copiado: " : "Copied: ") + list.length + " " + (list.length === 1 ? "item" : t.items));
  }

  function doPaste(dstDir) {
    const targetDir = dstDir || curTab.path;
    if (!clip || !clip.paths || !clip.paths.length || targetDir === "THISPC" || targetDir === "HOME") return;
    setCtxMenu(null);
    const ep = clip.cut ? "/api/fs/move-many" : "/api/fs/copy-many";
    apiPost(ep, { paths: clip.paths, dstDir: targetDir }).then((r) => {
      if (clip.cut) setClip(null);
      setStatus((r && (r.msg || r.error)) || "");
      loadDir(curTab.path);
    });
  }

  function doDelete(paths, permanent = false) {
    const list = paths && paths.length ? paths : selectedItems.map((x) => x.full);
    if (!list.length) return;
    setCtxMenu(null);
    apiPost("/api/fs/delete-many", { paths: list, permanent }).then((r) => {
      setSelectedPaths([]);
      setAnchorIdx(-1);
      setStatus((r && (r.msg || r.error)) || "");
      loadDir(curTab.path);
    });
  }

  function startRename(item) {
    const target = item || selItem;
    if (!target || !canMod) return;
    setCtxMenu(null);
    setSelectedPaths([target.full]);
    setRenameText(target.name);
    setRenaming(true);
  }

  function commitRename() {
    if (!selItem || !renameText.trim()) {
      setRenaming(false);
      return;
    }
    apiPost("/api/fs/rename", { from: selItem.full, newName: renameText.trim() }).then((r) => {
      setRenaming(false);
      setStatus((r && (r.msg || r.error)) || "");
      loadDir(curTab.path);
    });
  }

  const pinnedFolders = [
    { label: t.desktop, path: prof + "\\Desktop", icon: icons.desktop || folderSrc },
    { label: t.downloads, path: prof + "\\Downloads", icon: icons.downloads || folderSrc },
    { label: t.documents, path: prof + "\\Documents", icon: icons.documents || folderSrc },
    { label: t.pictures, path: prof + "\\Pictures", icon: icons.pictures || folderSrc },
    { label: t.music, path: prof + "\\Music", icon: icons.music || folderSrc },
    { label: t.videos, path: prof + "\\Videos", icon: icons.videos || folderSrc },
    { label: userName, path: prof, icon: folderSrc },
  ];

  // Dynamic main pane width: 806px full, or 542px when 264px right Details pane is open
  const mainW = showDetails ? 542 : 806;
  const colsPerRow =
    viewMode === "xl" ? (showDetails ? 2 : 3) : viewMode === "lg" ? (showDetails ? 4 : 6) : viewMode === "md" ? (showDetails ? 5 : 7) : 2;

  const driveRows = [];
  for (let i = 0; i < drives.length; i += colsPerRow) {
    driveRows.push(drives.slice(i, i + colsPerRow));
  }

  const fGridCols =
    viewMode === "xl" ? (showDetails ? 3 : 5) : viewMode === "lg" ? (showDetails ? 4 : 6) : viewMode === "md" ? (showDetails ? 5 : 8) : (showDetails ? 5 : 8);
  const isGridView = canMod && (viewMode === "xl" || viewMode === "lg" || viewMode === "md" || viewMode === "sm");
  const fileGridRows = [];
  if (isGridView) {
    for (let i = 0; i < filtered.length; i += fGridCols) {
      fileGridRows.push(filtered.slice(i, i + fGridCols));
    }
  }

  // Sync exact layout boxes to Rust native Win32 input hook (for 144 FPS marquee, Drag & Drop, instant click & dblclick!)
  React.useEffect(() => {
    const resetScroll = prevPathRef.current !== curTab.path;
    prevPathRef.current = curTab.path;

    const hitItems = [];
    let maxScrollY = 0;
    if (canMod) {
      if (isGridView) {
        const boxW = viewMode === "xl" ? 132 : viewMode === "lg" ? 104 : viewMode === "md" ? 88 : 84;
        const boxH = viewMode === "xl" ? 136 : viewMode === "lg" ? 104 : viewMode === "md" ? 82 : 56;
        const totalRows = Math.ceil(filtered.length / fGridCols);
        maxScrollY = Math.max(0, totalRows * (boxH + 12) + 24 - 562);
        for (let i = 0; i < filtered.length; i++) {
          const it = filtered[i];
          const col = i % fGridCols;
          const row = Math.floor(i / fGridCols);
          const x1 = 248 + col * (boxW + 12);
          const y1 = 140 + row * (boxH + 12);
          hitItems.push({
            full: it.full,
            name: dispItemName(it.name),
            isDir: it.isDir,
            x1,
            y1,
            x2: x1 + boxW,
            y2: y1 + boxH,
          });
        }
      } else {
        maxScrollY = Math.max(0, filtered.length * 30 + 12 - 528);
        for (let i = 0; i < filtered.length; i++) {
          const it = filtered[i];
          const y1 = 164 + i * 30;
          hitItems.push({
            full: it.full,
            name: dispItemName(it.name),
            isDir: it.isDir,
            x1: 240,
            y1,
            x2: 232 + mainW - 8,
            y2: y1 + 28,
          });
        }
      }
    }

    const sidebarTargets = [];
    for (let i = 0; i < pinnedFolders.length; i++) {
      const y1 = 215 + i * 32;
      sidebarTargets.push({
        path: pinnedFolders[i].path,
        label: pinnedFolders[i].label,
        isRecycle: false,
        x1: 8,
        y1,
        x2: 224,
        y2: y1 + 30,
      });
    }
    const recY = 215 + pinnedFolders.length * 32;
    sidebarTargets.push({
      path: "__RECYCLE__",
      label: t.recycleBin,
      isRecycle: true,
      x1: 8,
      y1: recY,
      x2: 224,
      y2: recY + 30,
    });
    for (let di = 0; di < drives.length; di++) {
      const y1 = 520 + di * 30;
      sidebarTargets.push({
        path: drives[di].path,
        label: drives[di].label,
        isRecycle: false,
        x1: 8,
        y1,
        x2: 224,
        y2: y1 + 28,
      });
    }

    apiPost("/api/input/layout", {
      active: true,
      canMod,
      isPt: pt,
      expX: expOriginX,
      expY: expOriginY,
      mainW,
      isGrid: isGridView,
      hasPopup: Boolean(menuOpen || ctxMenu || renaming),
      resetScroll,
      maxScrollY,
      selected: selectedPaths,
      items: hitItems,
      sidebar: sidebarTargets,
    });
  }, [curTab.path, canMod, pt, expOriginX, expOriginY, mainW, isGridView, viewMode, menuOpen, ctxMenu, renaming, selectedPaths, filtered, drives]);

  // Deactivate Explorer native input capture when window unmounts
  React.useEffect(() => {
    return () => {
      apiPost("/api/input/layout", { active: false, canMod: false, items: [], sidebar: [], selected: [] });
    };
  }, []);

  function hitTestDriveAt(lx, ly) {
    if (canMod || lx < 232 || lx > 232 + mainW || ly < 176 || ly > 690) return null;
    if (viewMode === "tiles" || viewMode === "content") {
      const col = Math.floor((lx - 252) / 256);
      const row = Math.floor((ly - 180) / 76);
      if (col >= 0 && col < 2 && row >= 0) {
        const idx = row * 2 + col;
        if (idx >= 0 && idx < drives.length) return drives[idx];
      }
    } else if (viewMode === "xl" || viewMode === "lg" || viewMode === "md") {
      const boxW = viewMode === "xl" ? 210 : viewMode === "lg" ? 112 : 88;
      const boxH = viewMode === "xl" ? 188 : viewMode === "lg" ? 106 : 82;
      const col = Math.floor((lx - 252) / (boxW + 20));
      const row = Math.floor((ly - 180) / (boxH + 16));
      if (col >= 0 && col < colsPerRow && row >= 0) {
        const idx = row * colsPerRow + col;
        if (idx >= 0 && idx < drives.length) return drives[idx];
      }
    } else {
      const idx = Math.floor((ly - 180) / 34);
      if (idx >= 0 && idx < drives.length) return drives[idx];
    }
    return null;
  }

  // Native Win32 Event Consumer: instant click, dblclick, bg_click, marquee_done, drop_done, rclick, keyboard shortcuts
  const liveRef = React.useRef({});
  liveRef.current = {
    curTab,
    canMod,
    filtered,
    selectedItems,
    selectedPaths,
    anchorIdx,
    drives,
    clip,
    renaming,
    viewMode,
    mainW,
    isGridView,
    fGridCols,
    expOriginX,
    expOriginY,
  };

  React.useEffect(() => {
    const id = setInterval(() => {
      try {
        const p = pollNativeEvents();
        const processEvents = (evs) => {
          if (!Array.isArray(evs) || evs.length === 0) return;
          const st = liveRef.current;
          for (const ev of evs) {
            if (ev.type === "click") {
              setCtxMenu(null);
              setCtxSub("");
              setMenuOpen("");
              const idx = typeof ev.idx === "number" ? ev.idx : st.filtered.findIndex((x) => x.full === ev.path);
              if (ev.ctrl) {
                setSelectedPaths((prev) =>
                  prev.includes(ev.path) ? prev.filter((x) => x !== ev.path) : prev.concat([ev.path])
                );
                setAnchorIdx(idx);
              } else if (ev.shift && st.anchorIdx >= 0 && idx >= 0) {
                const lo = Math.min(st.anchorIdx, idx);
                const hi = Math.max(st.anchorIdx, idx);
                setSelectedPaths(st.filtered.slice(lo, hi + 1).map((x) => x.full));
              } else {
                setSelectedPaths([ev.path]);
                setAnchorIdx(idx);
              }
            } else if (ev.type === "dblclick") {
              setCtxMenu(null);
              setCtxSub("");
              setMenuOpen("");
              if (ev.isDir) {
                navigate(ev.path);
              } else {
                apiPost("/api/launch", { app: "open", target: ev.path });
              }
            } else if (ev.type === "bg_click") {
              setCtxMenu(null);
              setCtxSub("");
              setMenuOpen("");
              setSelectedPaths([]);
              setAnchorIdx(-1);
            } else if (ev.type === "marquee_done") {
              setCtxMenu(null);
              setCtxSub("");
              setSelectedPaths(Array.isArray(ev.paths) ? ev.paths : []);
            } else if (ev.type === "drop_done") {
              const paths = Array.isArray(ev.paths) ? ev.paths : [];
              if (paths.length > 0 && ev.targetPath) {
                if (ev.isRecycle) {
                  doDelete(paths, false);
                } else {
                  const ep = ev.copy ? "/api/fs/copy-many" : "/api/fs/move-many";
                  apiPost(ep, { paths, dstDir: ev.targetPath }).then((r) => {
                    setSelectedPaths([]);
                    setStatus((r && (r.msg || r.error)) || "");
                    loadDir(st.curTab.path);
                  });
                }
              }
            } else if (ev.type === "key") {
              if (st.renaming) {
                if (ev.key === "Escape") setRenaming(false);
                else if (ev.key === "Enter") commitRename();
                continue;
              }
              if (ev.key === "Ctrl+A" && st.canMod) {
                setSelectedPaths(st.filtered.map((x) => x.full));
              } else if (ev.key === "Ctrl+C" && st.canMod && st.selectedItems.length > 0) {
                doCopy(st.selectedItems.map((x) => x.full));
              } else if (ev.key === "Ctrl+X" && st.canMod && st.selectedItems.length > 0) {
                doCut(st.selectedItems.map((x) => x.full));
              } else if (ev.key === "Ctrl+V" && st.canMod) {
                doPaste(st.curTab.path);
              } else if (ev.key === "Delete" && st.canMod && st.selectedItems.length > 0) {
                doDelete(st.selectedItems.map((x) => x.full), false);
              } else if (ev.key === "Shift+Delete" && st.canMod && st.selectedItems.length > 0) {
                doDelete(st.selectedItems.map((x) => x.full), true);
              } else if (ev.key === "F2" && st.canMod && st.selectedItems.length === 1) {
                startRename(st.selectedItems[0]);
              } else if (ev.key === "F5") {
                loadDir(st.curTab.path);
              } else if (ev.key === "Escape") {
                setMenuOpen("");
                setCtxMenu(null);
                setCtxSub("");
                setSelectedPaths([]);
              } else if (ev.key === "Enter" && st.selectedItems.length === 1) {
                const it = st.selectedItems[0];
                if (it.isDir) navigate(it.full);
                else apiPost("/api/launch", { app: "open", target: it.full });
              } else if ((ev.key === "Backspace" || ev.key === "Alt+Left") && st.curTab.hIdx > 0) {
                const ni = st.curTab.hIdx - 1;
                setTabs((prev) =>
                  prev.map((x, i) => (i === activeTab ? { ...x, hIdx: ni, path: x.hist[ni] } : x))
                );
              }
            } else if (ev.type === "rclick") {
              const ox = typeof ev.expX === "number" ? ev.expX : st.expOriginX;
              const oy = typeof ev.expY === "number" ? ev.expY : st.expOriginY;
              const sy = typeof ev.scrollY === "number" ? ev.scrollY : 0;
              const lx = ev.x - ox;
              const ly = ev.y - oy;
              if (lx < 0 || lx > 1040 || ly < 0 || ly > 720) {
                setCtxMenu(null);
                continue;
              }
              setMenuOpen("");
              const mx = Math.max(12, Math.min(1040 - 266, lx));
              const my = Math.max(44, Math.min(720 - 380, ly));

              if (st.canMod && lx >= 232 && lx <= 232 + st.mainW && ly >= 130 && ly <= 690) {
                let hitItem = null;
                let hitIdx = -1;
                if (st.isGridView) {
                  const boxW = st.viewMode === "xl" ? 132 : st.viewMode === "lg" ? 104 : st.viewMode === "md" ? 88 : 84;
                  const boxH = st.viewMode === "xl" ? 136 : st.viewMode === "lg" ? 104 : st.viewMode === "md" ? 82 : 56;
                  const col = Math.floor((lx - 248) / (boxW + 12));
                  const row = Math.floor((ly + sy - 140) / (boxH + 12));
                  if (col >= 0 && col < st.fGridCols && row >= 0) {
                    const idx = row * st.fGridCols + col;
                    if (idx >= 0 && idx < st.filtered.length) {
                      hitItem = st.filtered[idx];
                      hitIdx = idx;
                    }
                  }
                } else if (ly >= 164) {
                  const idx = Math.floor((ly + sy - 164) / 30);
                  if (idx >= 0 && idx < st.filtered.length && lx < 560) {
                    hitItem = st.filtered[idx];
                    hitIdx = idx;
                  }
                }

                if (hitItem) {
                  if (!st.selectedPaths.includes(hitItem.full)) {
                    setSelectedPaths([hitItem.full]);
                    setAnchorIdx(hitIdx);
                  }
                  openDynamicContextMenu(
                    mx,
                    my,
                    hitItem.isDir ? "dir" : "file",
                    hitItem.full,
                    hitItem,
                    null
                  );
                } else {
                  setSelectedPaths([]);
                  openDynamicContextMenu(mx, my, "bg", st.curTab.path, null, null);
                }
              } else {
                const hitDrive = hitTestDriveAt(lx, ly);
                if (hitDrive) {
                  setSelectedDrive(hitDrive.path);
                  openDynamicContextMenu(mx, my, "drive", hitDrive.path, null, hitDrive);
                } else {
                  setCtxMenu(null);
                }
              }
            }
          }
        };
        if (p && typeof p.then === "function") {
          p.then(processEvents).catch(() => {});
        } else {
          processEvents(p);
        }
      } catch {}
    }, 40);
    return () => clearInterval(id);
  }, [activeTab]);

  const viewMenuItems = [
    { id: "xl", label: t.vExtraLarge, icon: SVG.viewXL },
    { id: "lg", label: t.vLarge, icon: SVG.viewLg },
    { id: "md", label: t.vMedium, icon: SVG.viewMd },
    { id: "sm", label: t.vSmall, icon: SVG.viewSm },
    { id: "list", label: t.vList, icon: SVG.viewList },
    { id: "details", label: t.vDetails, icon: SVG.viewDet },
    { id: "tiles", label: t.vTiles, icon: SVG.viewTiles },
    { id: "content", label: t.vContent, icon: SVG.viewContent },
  ];

  return (
    <div className="relative w-[1040px] h-[720px] bg-[#ffffff] rounded-[8px] border border-[#cbd5e1] flex flex-col overflow-hidden">
      {/* 1. Tab Bar */}
      <div className="h-[38px] shrink-0 bg-[#e4ecf7] pl-2.5 pr-0 flex flex-row items-end justify-between">
        <div className="flex flex-row items-end gap-1">
          {tabs.map((tb, i) => (
            <div
              key={i}
              className={
                i === activeTab
                  ? "h-[31px] w-[196px] bg-[#f7f9fc] rounded-t-[6px] px-3 flex flex-row items-center justify-between text-[12px] text-[#1b1b1b]"
                  : "h-[29px] w-[160px] bg-[#d6e0ef] rounded-t-[6px] px-3 flex flex-row items-center justify-between text-[12px] text-[#475569]"
              }
              onClick={() => setActiveTab(i)}
            >
              <div className="flex flex-row items-center gap-2">
                <WinIcon src={tb.path === "THISPC" ? icons.thispc : folderSrc} size={15} />
                <span>{tabLabel(tb.path)}</span>
              </div>
              <div
                className="w-[18px] h-[18px] flex items-center justify-center"
                onClick={() => {
                  if (tabs.length === 1) return onClose();
                  const next = tabs.filter((_, idx) => idx !== i);
                  setTabs(next);
                  setActiveTab(Math.min(activeTab, next.length - 1));
                }}
              >
                <img src={SVG.winClose} className="w-[8px] h-[8px]" />
              </div>
            </div>
          ))}
          <div
            className="w-[28px] h-[28px] mb-[2px] rounded-[4px] flex items-center justify-center text-[#334155] text-[15px]"
            onClick={() => {
              setTabs([...tabs, { path: "THISPC", hist: ["THISPC"], hIdx: 0 }]);
              setActiveTab(tabs.length);
            }}
          >
            +
          </div>
        </div>
        <div className="h-[38px] flex items-start">
          <WindowControls onClose={onClose} />
        </div>
      </div>

      {/* 2. Navigation & Breadcrumb Address Bar */}
      <div className="h-[44px] shrink-0 bg-[#f7f9fc] pl-2.5 pr-3 flex flex-row items-center gap-1 border-b border-[#e5e9ef]">
        <div
          className="w-[30px] h-[30px] rounded-[4px] flex items-center justify-center"
          style={{ opacity: curTab.hIdx > 0 ? 1 : 0.35 }}
          onClick={() => {
            if (curTab.hIdx > 0) {
              const ni = curTab.hIdx - 1;
              setTabs(tabs.map((x, i) => (i === activeTab ? { ...x, hIdx: ni, path: x.hist[ni] } : x)));
            }
          }}
        >
          <img src={SVG.backArrow} className="w-[14px] h-[14px]" />
        </div>
        <div
          className="w-[30px] h-[30px] rounded-[4px] flex items-center justify-center"
          style={{ opacity: curTab.hIdx < curTab.hist.length - 1 ? 1 : 0.35 }}
          onClick={() => {
            if (curTab.hIdx < curTab.hist.length - 1) {
              const ni = curTab.hIdx + 1;
              setTabs(tabs.map((x, i) => (i === activeTab ? { ...x, hIdx: ni, path: x.hist[ni] } : x)));
            }
          }}
        >
          <img src={SVG.fwdArrow} className="w-[14px] h-[14px]" />
        </div>
        <div
          className="w-[30px] h-[30px] rounded-[4px] flex items-center justify-center"
          style={{ opacity: canMod ? 1 : 0.35 }}
          onClick={() => {
            if (!canMod) return;
            const trimmed = curTab.path.replace(/\\+$/, "");
            const idx = trimmed.lastIndexOf("\\");
            if (idx <= 2) navigate("THISPC");
            else navigate(trimmed.slice(0, idx));
          }}
        >
          <img src={SVG.upArrow} className="w-[14px] h-[14px]" />
        </div>
        <div
          className="w-[30px] h-[30px] rounded-[4px] flex items-center justify-center mr-1"
          onClick={() => loadDir(curTab.path)}
        >
          <img src={SVG.refresh} className="w-[14px] h-[14px]" />
        </div>

        <div className="w-[622px] h-[32px] bg-[#ffffff] border border-[#dce1e9] rounded-[5px] pl-3 pr-3 flex flex-row items-center gap-2 text-[12.5px] text-[#1b1b1b]">
          <WinIcon src={curTab.path === "THISPC" ? icons.thispc : folderSrc} size={15} />
          <span>{breadcrumb(curTab.path)}</span>
        </div>

        <div className="w-[228px] h-[32px] bg-[#ffffff] border border-[#dce1e9] rounded-[5px] pl-3 pr-2.5 flex flex-row items-center gap-2 ml-1">
          <input
            id="exp-search"
            className="w-[180px] h-[24px] bg-[#ffffff] text-[12px] text-[#1b1b1b]"
            value={search}
            placeholder={t.searchIn + tabLabel(curTab.path)}
            onChange={(e) => setSearch(e.target.value)}
          />
          <img src={SVG.searchGray} className="w-[13px] h-[13px] shrink-0" />
        </div>
      </div>

      {/* 3. Windows 11 Command Bar */}
      <div className="h-[46px] shrink-0 bg-[#ffffff] pl-3 pr-4 flex flex-row items-center justify-between border-b border-[#e5e7eb]">
        <div className="flex flex-row items-center gap-1">
          <div
            className="h-[32px] px-2.5 rounded-[5px] flex flex-row items-center gap-1.5 text-[12.5px] text-[#1b1b1b]"
            style={{ opacity: canMod ? 1 : 0.35 }}
            onClick={() => {
              setCtxMenu(null);
              if (canMod) setMenuOpen(menuOpen === "new" ? "" : "new");
            }}
          >
            <img src={SVG.expNew} className="w-[17px] h-[17px]" />
            <span>{t.newBtn}</span>
            <img src={SVG.chevDown} className="w-[9px] h-[9px]" />
          </div>

          <div className="w-[1px] h-[20px] bg-[#e5e7eb] mx-1.5" />

          <div
            className="w-[34px] h-[32px] rounded-[5px] flex items-center justify-center"
            style={{ opacity: canCutCopyDel ? 1 : 0.35 }}
            onClick={() => canCutCopyDel && doCut()}
          >
            <img src={SVG.expCut} className="w-[17px] h-[17px]" />
          </div>
          <div
            className="w-[34px] h-[32px] rounded-[5px] flex items-center justify-center"
            style={{ opacity: canCutCopyDel ? 1 : 0.35 }}
            onClick={() => canCutCopyDel && doCopy()}
          >
            <img src={SVG.expCopy} className="w-[17px] h-[17px]" />
          </div>
          <div
            className="w-[34px] h-[32px] rounded-[5px] flex items-center justify-center"
            style={{ opacity: canPaste ? 1 : 0.35 }}
            onClick={() => canPaste && doPaste()}
          >
            <img src={SVG.expPaste} className="w-[17px] h-[17px]" />
          </div>
          <div
            className="w-[34px] h-[32px] rounded-[5px] flex items-center justify-center"
            style={{ opacity: canRename ? 1 : 0.35 }}
            onClick={() => canRename && startRename()}
          >
            <img src={SVG.expRename} className="w-[17px] h-[17px]" />
          </div>
          <div
            className="w-[34px] h-[32px] rounded-[5px] flex items-center justify-center"
            style={{ opacity: canShare ? 1 : 0.35 }}
            onClick={() =>
              canShare &&
              apiPost("/api/copy-text", {
                text: selDriveObj
                  ? selDriveObj.path
                  : selectedItems.map((x) => x.full).join("\r\n"),
              }).then((r) => setStatus((r && r.msg) || ""))
            }
          >
            <img src={SVG.expShare} className="w-[17px] h-[17px]" />
          </div>
          <div
            className="w-[34px] h-[32px] rounded-[5px] flex items-center justify-center"
            style={{ opacity: canCutCopyDel ? 1 : 0.35 }}
            onClick={() => canCutCopyDel && doDelete()}
          >
            <img src={SVG.expDel} className="w-[17px] h-[17px]" />
          </div>

          <div className="w-[1px] h-[20px] bg-[#e5e7eb] mx-1.5" />

          <div
            className="h-[32px] px-2.5 rounded-[5px] flex flex-row items-center gap-1.5 text-[12.5px] text-[#1b1b1b]"
            onClick={() => {
              setCtxMenu(null);
              setMenuOpen(menuOpen === "sort" ? "" : "sort");
            }}
          >
            <img src={SVG.expSort} className="w-[16px] h-[16px]" />
            <span>{t.sort}</span>
            <img src={SVG.chevDown} className="w-[9px] h-[9px]" />
          </div>

          <div
            className={
              menuOpen === "view"
                ? "h-[32px] px-2.5 rounded-[5px] bg-[#f1f5f9] flex flex-row items-center gap-1.5 text-[12.5px] text-[#1b1b1b]"
                : "h-[32px] px-2.5 rounded-[5px] flex flex-row items-center gap-1.5 text-[12.5px] text-[#1b1b1b]"
            }
            onClick={() => {
              setCtxMenu(null);
              setMenuOpen(menuOpen === "view" ? "" : "view");
            }}
          >
            <img src={viewMode === "xl" ? SVG.viewXL : SVG.expView} className="w-[16px] h-[16px]" />
            <span>{t.view}</span>
            <img src={SVG.chevDown} className="w-[9px] h-[9px]" />
          </div>

          <div
            className="w-[32px] h-[32px] rounded-[5px] flex items-center justify-center text-[14px] text-[#1b1b1b] font-bold"
            onClick={() => {
              setCtxMenu(null);
              setMenuOpen(menuOpen === "more" ? "" : "more");
            }}
          >
            {"\u2022\u2022\u2022"}
          </div>
        </div>

        <div
          className={
            showDetails
              ? "h-[32px] px-2.5 rounded-[5px] bg-[#eef2f7] border border-[#dce2eb] flex flex-row items-center gap-1.5 text-[12.5px] text-[#1b1b1b]"
              : "h-[32px] px-2.5 rounded-[5px] flex flex-row items-center gap-1.5 text-[12.5px] text-[#1b1b1b]"
          }
          onClick={() => setShowDetails(!showDetails)}
        >
          <img src={SVG.expDetails} className="w-[16px] h-[16px]" />
          <span>{t.details}</span>
        </div>
      </div>

      {/* Inline Rename Bar */}
      {renaming && (
        <div className="h-[38px] shrink-0 bg-[#f8fafc] border-b border-[#e5e9ef] pl-3 pr-3 flex flex-row items-center gap-2">
          <span className="text-[12px] text-[#475569]">{t.rename}:</span>
          <input
            id="rename-in"
            className="w-[260px] h-[26px] bg-[#ffffff] border border-[#0078d4] rounded-[4px] px-2 text-[12px] text-[#1b1b1b]"
            value={renameText}
            onChange={(e) => setRenameText(e.target.value)}
          />
          <div className="px-3 py-1 rounded-[4px] bg-[#0078d4] text-[#ffffff] text-[12px]" onClick={commitRename}>
            OK
          </div>
          <div className="px-3 py-1 rounded-[4px] bg-[#e2e8f0] text-[#334155] text-[12px]" onClick={() => setRenaming(false)}>
            ×
          </div>
        </div>
      )}

      {/* 4. Main Body */}
      <div className="h-[562px] shrink-0 flex flex-row bg-[#ffffff]">
        {/* Left Navigation Tree */}
        <Ract.ScrollView
          id="exp-nav-tree"
          className="w-[232px] h-[562px] shrink-0 overflow-hidden bg-[#ffffff] border-r border-[#e5e7eb] pt-2 pb-3 pl-2 pr-2 flex flex-col gap-0.5"
        >
          <div
            className={
              curTab.path === "HOME"
                ? "h-[30px] pl-4 pr-2.5 rounded-[4px] bg-[#e5f1fb] flex flex-row items-center gap-2.5 text-[12.5px] text-[#1b1b1b]"
                : "h-[30px] pl-4 pr-2.5 rounded-[4px] flex flex-row items-center gap-2.5 text-[12.5px] text-[#1b1b1b]"
            }
            onClick={() => navigate("HOME")}
          >
            <WinIcon src={icons.home || SVG.navHome} size={16} />
            <span>{t.home}</span>
          </div>
          <div
            className="h-[30px] pl-4 pr-2.5 rounded-[4px] flex flex-row items-center gap-2.5 text-[12.5px] text-[#1b1b1b]"
            onClick={() => navigate(prof + "\\Pictures")}
          >
            <WinIcon src={icons.gallery || SVG.expGallery} size={16} />
            <span>{t.gallery}</span>
          </div>

          <div className="h-[1px] bg-[#e5e7eb] my-2 mx-2" />

          {pinnedFolders.map((pf, idx) => (
            <div
              key={"pf-" + idx}
              className={
                curTab.path.toLowerCase() === pf.path.toLowerCase()
                  ? "h-[30px] pl-4 pr-2.5 rounded-[4px] bg-[#e5f1fb] flex flex-row items-center justify-between text-[12.5px] text-[#1b1b1b]"
                  : "h-[30px] pl-4 pr-2.5 rounded-[4px] flex flex-row items-center justify-between text-[12.5px] text-[#1b1b1b]"
              }
              onClick={() => navigate(pf.path)}
            >
              <div className="flex flex-row items-center gap-2.5">
                <WinIcon src={pf.icon} size={16} />
                <span>{pf.label}</span>
              </div>
              <img src={SVG.expPin} className="w-[11px] h-[11px] shrink-0" />
            </div>
          ))}

          {/* Lixeira (also a native Drag & Drop target!) */}
          <div
            className="h-[30px] pl-4 pr-2.5 rounded-[4px] flex flex-row items-center justify-between text-[12.5px] text-[#1b1b1b]"
            onClick={() => apiPost("/api/launch", { app: "recycle" })}
          >
            <div className="flex flex-row items-center gap-2.5">
              <WinIcon src={icons.recycle || folderSrc} size={16} />
              <span>{t.recycleBin}</span>
            </div>
            <img src={SVG.expPin} className="w-[11px] h-[11px] shrink-0" />
          </div>

          <div className="h-[1px] bg-[#e5e7eb] my-2 mx-2" />

          {/* Expandable "Este Computador" Tree */}
          <div
            className={
              curTab.path === "THISPC"
                ? "h-[30px] pl-1.5 pr-2 rounded-[4px] bg-[#cce8ff] border border-[#99d1ff] flex flex-row items-center gap-1.5 text-[12.5px] text-[#1b1b1b]"
                : "h-[30px] pl-1.5 pr-2 rounded-[4px] flex flex-row items-center gap-1.5 text-[12.5px] text-[#1b1b1b]"
            }
            onClick={() => navigate("THISPC")}
          >
            <div
              className="w-[16px] h-[16px] flex items-center justify-center"
              onClick={() => setThisPcOpen(!thisPcOpen)}
            >
              <img src={thisPcOpen ? SVG.chevDown : SVG.chevRight} className="w-[10px] h-[10px]" />
            </div>
            <WinIcon src={icons.thispc} size={16} />
            <span>{t.thisPc}</span>
          </div>

          {thisPcOpen &&
            drives.map((d, di) => {
              const isOpen = Boolean(expandedDrives[d.path]);
              const subs = driveSubfolders[d.path] || [];
              return (
                <div key={"drv-" + di} className="flex flex-col">
                  <div
                    className={
                      curTab.path.toLowerCase() === d.path.toLowerCase()
                        ? "h-[28px] pl-4 pr-2 rounded-[4px] bg-[#cce8ff] border border-[#99d1ff] flex flex-row items-center gap-1.5 text-[12.5px] text-[#1b1b1b]"
                        : "h-[28px] pl-4 pr-2 rounded-[4px] flex flex-row items-center gap-1.5 text-[12.5px] text-[#1b1b1b]"
                    }
                    onClick={() => navigate(d.path)}
                  >
                    <div
                      className="w-[16px] h-[16px] flex items-center justify-center"
                      onClick={() => toggleDriveExpand(d.path)}
                    >
                      <img src={isOpen ? SVG.chevDown : SVG.chevRight} className="w-[10px] h-[10px]" />
                    </div>
                    <WinIcon src={d.icon} size={16} />
                    <span>{d.label}</span>
                  </div>

                  {isOpen &&
                    subs.map((sf, si) => (
                      <div
                        key={"sf-" + si}
                        className={
                          curTab.path.toLowerCase() === sf.full.toLowerCase()
                            ? "h-[26px] pl-7 pr-2 rounded-[4px] bg-[#e5f1fb] flex flex-row items-center gap-1.5 text-[12px] text-[#1b1b1b]"
                            : "h-[26px] pl-7 pr-2 rounded-[4px] flex flex-row items-center gap-1.5 text-[12px] text-[#1b1b1b]"
                        }
                        onClick={() => navigate(sf.full)}
                      >
                        <img src={SVG.chevRight} className="w-[9px] h-[9px] shrink-0" />
                        <WinIcon src={folderSrc} size={15} />
                        <span>{sf.name.length > 18 ? sf.name.slice(0, 17) + "..." : sf.name}</span>
                      </div>
                    ))}
                </div>
              );
            })}
        </Ract.ScrollView>

        {/* Center Main Pane (NO competing parent onClick! Native Win32 input.rs handles click, dblclick, marquee, DnD!) */}
        <div className="h-[562px] shrink-0 bg-[#ffffff] flex flex-col" style={{ width: mainW + "px" }}>
          {curTab.path === "THISPC" || curTab.path === "HOME" ? (
            <Ract.ScrollView
              id="exp-thispc-main"
              className="h-[562px] overflow-hidden pl-5 pr-5 pt-4 pb-4 flex flex-col gap-3"
              style={{ width: mainW + "px" }}
            >
              <div className="flex flex-row items-center gap-2">
                <img src={SVG.chevDown} className="w-[10px] h-[10px]" />
                <span className="text-[13px] text-[#1d5b96]">{t.devicesDrives}</span>
                <div className="flex-1 h-[1px] bg-[#e5e7eb] ml-2" />
              </div>

              {viewMode === "xl" || viewMode === "lg" || viewMode === "md" ? (
                <div className="flex flex-col gap-4 pt-1">
                  {driveRows.map((row, ri) => (
                    <div key={ri} className="flex flex-row gap-5">
                      {row.map((d) => {
                        const isSel = selectedDrive === d.path;
                        const boxW = viewMode === "xl" ? 210 : viewMode === "lg" ? 112 : 88;
                        const boxH = viewMode === "xl" ? 188 : viewMode === "lg" ? 106 : 82;
                        const icSz = viewMode === "xl" ? 128 : viewMode === "lg" ? 64 : 44;
                        return (
                          <div
                            key={d.path}
                            className={
                              isSel
                                ? "rounded-[3px] bg-[#e0f0fc] border border-[#99d1ff] flex flex-col items-center justify-center gap-2.5"
                                : "rounded-[3px] bg-[#ffffff] flex flex-col items-center justify-center gap-2.5"
                            }
                            style={{ width: boxW + "px", height: boxH + "px" }}
                            onClick={() => {
                              const now = Date.now();
                              const isDbl =
                                lastDriveClickRef.current.key === d.path &&
                                now - lastDriveClickRef.current.ts < 450;
                              lastDriveClickRef.current = { key: d.path, ts: now };
                              if (isDbl) navigate(d.path);
                              else setSelectedDrive(d.path);
                            }}
                          >
                            <WinIcon src={d.icon} size={icSz} />
                            <div className="text-[12px] text-[#1b1b1b] text-center">{d.label}</div>
                          </div>
                        );
                      })}
                    </div>
                  ))}
                </div>
              ) : viewMode === "details" || viewMode === "list" || viewMode === "sm" ? (
                <div className="flex flex-col gap-1 pt-1">
                  {drives.map((d) => {
                    const isSel = selectedDrive === d.path;
                    return (
                      <div
                        key={d.path}
                        className={
                          isSel
                            ? "h-[30px] px-2.5 rounded-[4px] bg-[#e5f1fb] flex flex-row items-center justify-between text-[12.5px] text-[#1b1b1b]"
                            : "h-[30px] px-2.5 rounded-[4px] flex flex-row items-center justify-between text-[12.5px] text-[#1b1b1b]"
                        }
                        onClick={() => {
                          const now = Date.now();
                          const isDbl =
                            lastDriveClickRef.current.key === d.path &&
                            now - lastDriveClickRef.current.ts < 450;
                          lastDriveClickRef.current = { key: d.path, ts: now };
                          if (isDbl) navigate(d.path);
                          else setSelectedDrive(d.path);
                        }}
                      >
                        <div className="flex flex-row items-center gap-2.5">
                          <WinIcon src={d.icon} size={18} />
                          <span>{d.label}</span>
                        </div>
                        <span className="text-[12px] text-[#5c5c5c]">
                          {d.driveType || "Disco Local"} {"  \u00b7  "} {fmtDriveCap(d.freeGB, d.totalGB, pt)}
                        </span>
                      </div>
                    );
                  })}
                </div>
              ) : (
                <div className="flex flex-col gap-3 pt-1">
                  {driveRows.map((row, ri) => (
                    <div key={ri} className="flex flex-row gap-3">
                      {row.map((d) => {
                        const usedRatio =
                          typeof d.usedRatio === "number"
                            ? Math.max(0, Math.min(1, d.usedRatio))
                            : d.totalGB > 0
                              ? Math.max(0, Math.min(1, (d.totalGB - d.freeGB) / d.totalGB))
                              : 0;
                        const barColor = usedRatio >= 0.9 ? "#da2626" : "#26a0da";
                        const fillPx = usedRatio < 0.01 ? 0 : Math.round(usedRatio * 176);
                        const isSel = selectedDrive === d.path;
                        return (
                          <div
                            key={d.path}
                            className={
                              isSel
                                ? "w-[244px] h-[64px] bg-[#e5e8ec] border border-[#8e959e] rounded-[2px] pl-2.5 pr-3 flex flex-row items-center gap-2.5"
                                : "w-[244px] h-[64px] bg-[#ffffff] rounded-[2px] pl-2.5 pr-3 flex flex-row items-center gap-2.5"
                            }
                            onClick={() => {
                              const now = Date.now();
                              const isDbl =
                                lastDriveClickRef.current.key === d.path &&
                                now - lastDriveClickRef.current.ts < 450;
                              lastDriveClickRef.current = { key: d.path, ts: now };
                              if (isDbl) navigate(d.path);
                              else setSelectedDrive(d.path);
                            }}
                          >
                            <WinIcon src={d.icon} size={42} />
                            <div className="flex flex-col gap-[3px]">
                              <div className="text-[12.5px] text-[#1b1b1b]">{d.label}</div>
                              <div className="w-[176px] h-[14px] bg-[#e6e6e6] border border-[#bcbcbc] overflow-hidden flex flex-row">
                                {fillPx > 0 && (
                                  <div
                                    style={{
                                      width: fillPx + "px",
                                      height: "14px",
                                      backgroundColor: barColor,
                                    }}
                                  />
                                )}
                              </div>
                              <div className="text-[11.5px] text-[#5c5c5c]">
                                {fmtDriveCap(d.freeGB, d.totalGB, pt)}
                              </div>
                            </div>
                          </div>
                        );
                      })}
                    </div>
                  ))}
                </div>
              )}
            </Ract.ScrollView>
          ) : isGridView ? (
            /* Folder Icon Grid View */
            <Ract.ScrollView
              id={"exp-files-grid-" + curTab.path}
              className="h-[562px] overflow-hidden pl-4 pr-4 pt-3 pb-3 flex flex-col gap-3"
              style={{ width: mainW + "px" }}
            >
              {fileGridRows.map((row, ri) => (
                <div key={ri} className="flex flex-row gap-3">
                  {row.map((item) => {
                    const isSel = selectedPaths.includes(item.full);
                    const isCut = clip && clip.cut && clip.paths.includes(item.full);
                    const icSz = viewMode === "xl" ? 96 : viewMode === "lg" ? 64 : viewMode === "md" ? 44 : 24;
                    const boxW = viewMode === "xl" ? 132 : viewMode === "lg" ? 104 : viewMode === "md" ? 88 : 84;
                    const boxH = viewMode === "xl" ? 136 : viewMode === "lg" ? 104 : viewMode === "md" ? 82 : 56;
                    const label = dispItemName(item.name);
                    const fileIc = item.iconKey ? iconMap[item.iconKey] : "";
                    return (
                      <div
                        key={item.full}
                        className={
                          isSel
                            ? "rounded-[4px] bg-[#cce8ff] flex flex-col items-center justify-center gap-1.5 px-1"
                            : "rounded-[4px] flex flex-col items-center justify-center gap-1.5 px-1"
                        }
                        style={{ width: boxW + "px", height: boxH + "px", opacity: isCut ? 0.45 : 1 }}
                      >
                        <WinIcon src={item.isDir ? folderSrc : fileIc || folderSrc} size={icSz} />
                        <div className="text-[11.5px] text-[#1b1b1b] text-center">
                          {label.length > 14 ? label.slice(0, 12) + "..." : label}
                        </div>
                      </div>
                    );
                  })}
                </div>
              ))}
            </Ract.ScrollView>
          ) : (
            /* Folder Details Table View */
            <div className="h-[562px] flex flex-col bg-[#ffffff]" style={{ width: mainW + "px" }}>
              <div className="h-[32px] shrink-0 border-b border-[#edf1f5] pl-4 pr-3 flex flex-row items-center text-[12px] text-[#5c5c5c]">
                <div
                  className={showDetails ? "w-[220px]" : "w-[340px]"}
                  onClick={() => {
                    setSortBy("name");
                    setSortAsc(!sortAsc);
                  }}
                >
                  {t.name + " " + (sortBy === "name" ? (sortAsc ? "\u2191" : "\u2193") : "")}
                </div>
                <div
                  className={showDetails ? "w-[130px]" : "w-[155px]"}
                  onClick={() => {
                    setSortBy("mtime");
                    setSortAsc(!sortAsc);
                  }}
                >
                  {t.dateMod}
                </div>
                <div
                  className={showDetails ? "w-[110px]" : "w-[165px]"}
                  onClick={() => {
                    setSortBy("type");
                    setSortAsc(!sortAsc);
                  }}
                >
                  {t.type}
                </div>
                {!showDetails && (
                  <div
                    className="w-[90px]"
                    onClick={() => {
                      setSortBy("size");
                      setSortAsc(!sortAsc);
                    }}
                  >
                    {t.size}
                  </div>
                )}
              </div>

              <Ract.ScrollView
                id={"exp-files-" + curTab.path}
                className="h-[528px] overflow-hidden pl-2 pr-2 pt-1 pb-1 flex flex-col gap-0.5"
              >
                {filtered.map((item) => {
                  const isSel = selectedPaths.includes(item.full);
                  const isCut = clip && clip.cut && clip.paths.includes(item.full);
                  const label = dispItemName(item.name);
                  const maxLen = showDetails ? 24 : 42;
                  const fileIc = item.iconKey ? iconMap[item.iconKey] : "";
                  return (
                    <div
                      key={item.full}
                      className={
                        isSel
                          ? "h-[28px] px-2 rounded-[4px] bg-[#cce8ff] flex flex-row items-center text-[12.5px] text-[#1b1b1b]"
                          : "h-[28px] px-2 rounded-[4px] flex flex-row items-center text-[12.5px] text-[#1b1b1b]"
                      }
                      style={{ opacity: isCut ? 0.45 : 1 }}
                    >
                      <div className={(showDetails ? "w-[220px]" : "w-[340px]") + " flex flex-row items-center gap-2.5"}>
                        <WinIcon src={item.isDir ? folderSrc : fileIc || folderSrc} size={16} />
                        <span>{label.length > maxLen ? label.slice(0, maxLen - 2) + "..." : label}</span>
                      </div>
                      <div className={(showDetails ? "w-[130px]" : "w-[155px]") + " text-[#5c5c5c]"}>
                        {fmtDate(item.mtime)}
                      </div>
                      <div className={(showDetails ? "w-[110px]" : "w-[165px]") + " text-[#5c5c5c]"}>
                        {item.type}
                      </div>
                      {!showDetails && (
                        <div className="w-[90px] text-[#5c5c5c]">{item.isDir ? "" : fmtSize(item.size)}</div>
                      )}
                    </div>
                  );
                })}
              </Ract.ScrollView>
            </div>
          )}
        </div>

        {/* Right Details Pane */}
        {showDetails && (
          <div className="w-[264px] h-[562px] shrink-0 bg-[#ffffff] border-l border-[#e5e7eb] flex flex-col">
            <div className="w-[263px] h-[196px] shrink-0 bg-[#f6f7f9] flex items-center justify-center">
              <WinIcon
                src={
                  selDriveObj
                    ? selDriveObj.icon
                    : selItem
                      ? selItem.isDir
                        ? folderSrc
                        : (selItem.iconKey && iconMap[selItem.iconKey]) || folderSrc
                      : icons.thispc || folderSrc
                }
                size={96}
              />
            </div>

            <div className="w-[263px] pl-5 pr-5 pt-5 flex flex-col gap-4">
              {selDriveObj ? (
                <>
                  <div className="text-[15px] font-semibold text-[#1b1b1b]">{selDriveObj.label}</div>
                  <div className="flex flex-col gap-2.5">
                    <div className="text-[12.5px] font-semibold text-[#1b1b1b]">{t.details}</div>
                    {[
                      [t.type, selDriveObj.driveType || (pt ? "Disco Local" : "Local Disk")],
                      [
                        t.spaceUsed,
                        Math.round(
                          (typeof selDriveObj.usedRatio === "number"
                            ? selDriveObj.usedRatio
                            : selDriveObj.totalGB > 0
                              ? (selDriveObj.totalGB - selDriveObj.freeGB) / selDriveObj.totalGB
                              : 0) * 100
                        ) + "%",
                      ],
                      [t.spaceFree, fmtGbSingle(selDriveObj.freeGB, pt)],
                      [t.totalSize, fmtGbSingle(selDriveObj.totalGB, pt)],
                      [t.fileSystem, selDriveObj.fsType || "NTFS"],
                      [t.bitLocker, t.off],
                    ].map(([k, v], ri) => (
                      <div key={ri} className="w-[223px] flex flex-row items-center justify-between text-[12px]">
                        <span className="text-[#5c5c5c]">{k}</span>
                        <span className="text-[#1b1b1b]">{v}</span>
                      </div>
                    ))}
                  </div>
                  <div
                    className="w-[116px] h-[32px] mt-1 rounded-[5px] bg-[#ffffff] border border-[#d6dae0] flex flex-row items-center justify-center gap-2 text-[12px] text-[#1b1b1b]"
                    onClick={() => apiPost("/api/launch", { app: "properties", target: selDriveObj.path })}
                  >
                    <img src={SVG.icProperties} className="w-[14px] h-[14px]" />
                    <span>{t.properties}</span>
                  </div>
                </>
              ) : selectedItems.length > 1 ? (
                <>
                  <div className="text-[14.5px] font-semibold text-[#1b1b1b]">
                    {selectedItems.length + " " + (pt ? "itens selecionados" : "items selected")}
                  </div>
                  <div className="text-[12px] text-[#5c5c5c]">
                    {t.size + ": " + fmtSize(selectedItems.reduce((s, x) => s + (x.size || 0), 0))}
                  </div>
                </>
              ) : selItem ? (
                <>
                  <div className="text-[14.5px] font-semibold text-[#1b1b1b]">
                    {dispItemName(selItem.name).length > 26
                      ? dispItemName(selItem.name).slice(0, 24) + "..."
                      : dispItemName(selItem.name)}
                  </div>
                  <div className="flex flex-col gap-2.5">
                    <div className="text-[12.5px] font-semibold text-[#1b1b1b]">{t.details}</div>
                    {[
                      [t.type, selItem.type],
                      [t.dateMod, fmtDate(selItem.mtime)],
                      [t.size, selItem.isDir ? "-" : fmtSize(selItem.size)],
                    ].map(([k, v], ri) => (
                      <div key={ri} className="w-[223px] flex flex-row items-center justify-between text-[12px]">
                        <span className="text-[#5c5c5c]">{k}</span>
                        <span className="text-[#1b1b1b]">{v}</span>
                      </div>
                    ))}
                  </div>
                  <div
                    className="w-[116px] h-[32px] mt-1 rounded-[5px] bg-[#ffffff] border border-[#d6dae0] flex flex-row items-center justify-center gap-2 text-[12px] text-[#1b1b1b]"
                    onClick={() => apiPost("/api/launch", { app: "properties", target: selItem.full })}
                  >
                    <img src={SVG.icProperties} className="w-[14px] h-[14px]" />
                    <span>{t.properties}</span>
                  </div>
                </>
              ) : (
                <>
                  <div className="text-[14.5px] font-semibold text-[#1b1b1b]">
                    {tabLabel(curTab.path) +
                      " (" +
                      (curTab.path === "THISPC" ? drives.length : filtered.length) +
                      " " +
                      t.items +
                      ")"}
                  </div>
                  <div className="w-[223px] rounded-[6px] bg-[#fbfcfe] border border-[#e5e7eb] p-3 flex flex-row items-start gap-2.5">
                    <img src={SVG.icInfoCircle} className="w-[16px] h-[16px] shrink-0 mt-0.5" />
                    <div className="text-[12px] text-[#334155] leading-[17px]">
                      {t.selectSingleHint}
                    </div>
                  </div>
                </>
              )}
            </div>
          </div>
        )}
      </div>

      {/* 5. Status Bar */}
      <div className="h-[28px] shrink-0 bg-[#fbfcfe] border-t border-[#e5e7eb] pl-3.5 pr-2.5 flex flex-row items-center justify-between text-[11.5px] text-[#475569]">
        <div>
          {(curTab.path === "THISPC" ? drives.length : filtered.length) +
            " " +
            t.items +
            (selDriveObj
              ? "   |   1 " + (pt ? "item selecionado" : "item selected")
              : selectedItems.length > 0
                ? "   |   " +
                  selectedItems.length +
                  " " +
                  (selectedItems.length === 1
                    ? pt ? "item selecionado" : "item selected"
                    : pt ? "itens selecionados" : "items selected")
                : "") +
            (status ? "   |   " + status : "")}
        </div>
        <div className="flex flex-row items-center gap-1">
          <div
            className={
              viewMode === "details" || viewMode === "tiles"
                ? "w-[22px] h-[20px] rounded-[3px] bg-[#e0f0fc] border border-[#0078d4] flex items-center justify-center"
                : "w-[22px] h-[20px] rounded-[3px] flex items-center justify-center"
            }
            onClick={() => setViewMode(curTab.path === "THISPC" ? "tiles" : "details")}
          >
            <img src={SVG.viewDet} className="w-[13px] h-[13px]" />
          </div>
          <div
            className={
              viewMode === "xl" || viewMode === "lg"
                ? "w-[22px] h-[20px] rounded-[3px] bg-[#e0f0fc] border border-[#0078d4] flex items-center justify-center"
                : "w-[22px] h-[20px] rounded-[3px] flex items-center justify-center"
            }
            onClick={() => setViewMode("xl")}
          >
            <img src={SVG.viewXL} className="w-[13px] h-[13px]" />
          </div>
        </div>
      </div>

      {/* DYNAMIC WINDOWS 11 RIGHT-CLICK CONTEXT MENU (Real Registry Verbs + File Assoc Handler!) */}
      {ctxMenu && (
        <div
          className="absolute w-[262px] bg-[#ffffff] border border-[#d6dae0] rounded-[8px] p-1.5 flex flex-col gap-0.5"
          style={{ left: ctxMenu.x + "px", top: ctxMenu.y + "px" }}
        >
          {/* MODE 1: Folder Background Right-Click (matches media_1796565134060_fd1897d7.png!) */}
          {ctxMenu.kind === "bg" ? (
            <>
              <div
                className="h-[28px] pl-8 pr-2.5 rounded-[4px] flex flex-row items-center justify-between text-[12.5px] text-[#1b1b1b]"
                onClick={() => setCtxSub(ctxSub === "view" ? "" : "view")}
              >
                <span>{pt ? "Exibir" : "View"}</span>
                <img src={SVG.chevRight} className="w-[10px] h-[10px]" />
              </div>
              <div
                className="h-[28px] pl-8 pr-2.5 rounded-[4px] flex flex-row items-center justify-between text-[12.5px] text-[#1b1b1b]"
                onClick={() => setCtxSub(ctxSub === "sort" ? "" : "sort")}
              >
                <span>{pt ? "Classificar por" : "Sort by"}</span>
                <img src={SVG.chevRight} className="w-[10px] h-[10px]" />
              </div>
              <div
                className="h-[28px] pl-8 pr-2.5 rounded-[4px] flex flex-row items-center text-[12.5px] text-[#1b1b1b]"
                onClick={() => {
                  loadDir(curTab.path);
                  setCtxMenu(null);
                }}
              >
                {pt ? "Atualizar" : "Refresh"}
              </div>

              <div className="h-[1px] bg-[#e5e7eb] my-1 mx-1" />

              <div
                className="h-[28px] pl-8 pr-2.5 rounded-[4px] flex flex-row items-center text-[12.5px] text-[#1b1b1b]"
                style={{ opacity: canPaste ? 1 : 0.4 }}
                onClick={() => canPaste && doPaste(curTab.path)}
              >
                {t.paste}
              </div>

              <div className="h-[1px] bg-[#e5e7eb] my-1 mx-1" />

              {/* Built-in Terminal + ALL real installed Windows Registry Directory\Background\shell verbs! */}
              <div
                className="h-[28px] pl-2 pr-2.5 rounded-[4px] flex flex-row items-center gap-2.5 text-[12.5px] text-[#1b1b1b]"
                onClick={() => {
                  apiPost("/api/launch", { app: "cmd", target: curTab.path });
                  setCtxMenu(null);
                }}
              >
                <WinIcon src={icons.terminal} size={16} />
                <span>{pt ? "Abrir no Terminal" : "Open in Terminal"}</span>
              </div>

              {(ctxMenu.dynItems || []).map((dv, idx) => (
                <div
                  key={"bgv-" + idx}
                  className="h-[28px] pl-2 pr-2.5 rounded-[4px] flex flex-row items-center gap-2.5 text-[12.5px] text-[#1b1b1b]"
                  onClick={() => {
                    apiPost("/api/shell/exec-verb", {
                      kind: ctxMenu.kind,
                      verb: dv.verb || "",
                      target: ctxMenu.targetPath,
                    });
                    setCtxMenu(null);
                  }}
                >
                  {dv.icon ? <WinIcon src={dv.icon} size={16} /> : <div className="w-[16px] h-[16px]" />}
                  <span>{dv.label.length > 29 ? dv.label.slice(0, 27) + "..." : dv.label}</span>
                </div>
              ))}

              <div className="h-[1px] bg-[#e5e7eb] my-1 mx-1" />

              <div
                className="h-[28px] pl-8 pr-2.5 rounded-[4px] flex flex-row items-center justify-between text-[12.5px] text-[#1b1b1b]"
                onClick={() => setCtxSub(ctxSub === "new" ? "" : "new")}
              >
                <span>{t.newBtn}</span>
                <img src={SVG.chevRight} className="w-[10px] h-[10px]" />
              </div>

              <div className="h-[1px] bg-[#e5e7eb] my-1 mx-1" />

              <div
                className="h-[28px] pl-8 pr-2.5 rounded-[4px] flex flex-row items-center text-[12.5px] text-[#1b1b1b]"
                onClick={() => {
                  apiPost("/api/launch", { app: "properties", target: curTab.path });
                  setCtxMenu(null);
                }}
              >
                {t.properties}
              </div>
            </>
          ) : (
            /* MODE 2: File / Folder / Drive Dynamic Context Menu (matches media_1796565138929_25670730.png!) */
            <>
              {/* Bold Default Action + Registered Windows Handler */}
              <div
                className="h-[30px] pl-8 pr-2.5 rounded-[4px] flex flex-row items-center justify-between text-[12.5px] text-[#1b1b1b]"
                onClick={() => {
                  const target = ctxMenu.targetPath;
                  const isDirOrDrive = ctxMenu.kind === "dir" || ctxMenu.kind === "drive";
                  setCtxMenu(null);
                  if (isDirOrDrive) navigate(target);
                  else apiPost("/api/launch", { app: "open", target });
                }}
              >
                <span className="font-semibold">{t.openBtn}</span>
                {ctxMenu.handler && (
                  <span className="text-[11px] text-[#64748b]">
                    {ctxMenu.handler.length > 18 ? ctxMenu.handler.slice(0, 16) + "..." : ctxMenu.handler}
                  </span>
                )}
              </div>

              {(ctxMenu.kind === "dir" || ctxMenu.kind === "drive") && (
                <div
                  className="h-[28px] pl-8 pr-2.5 rounded-[4px] flex flex-row items-center text-[12.5px] text-[#1b1b1b]"
                  onClick={() => openInNewTab(ctxMenu.targetPath)}
                >
                  {pt ? "Abrir em nova guia" : "Open in new tab"}
                </div>
              )}

              {/* ALL Real Dynamic Windows Registry Shell Verbs for this file/folder (Edit, Print, Run as Admin, VS Code, Notepad++, GitKraken, Defender...) */}
              {(ctxMenu.dynItems || []).map((dv, idx) => (
                <div
                  key={"fv-" + idx}
                  className="h-[28px] pl-2 pr-2.5 rounded-[4px] flex flex-row items-center gap-2.5 text-[12.5px] text-[#1b1b1b]"
                  onClick={() => {
                    apiPost("/api/shell/exec-verb", {
                      kind: ctxMenu.kind,
                      verb: dv.verb || "",
                      target: ctxMenu.targetPath,
                    });
                    setCtxMenu(null);
                  }}
                >
                  {dv.icon ? <WinIcon src={dv.icon} size={16} /> : <div className="w-[16px] h-[16px]" />}
                  <span>{dv.label.length > 29 ? dv.label.slice(0, 27) + "..." : dv.label}</span>
                </div>
              ))}

              <div className="h-[1px] bg-[#e5e7eb] my-1 mx-1" />

              <div
                className="h-[28px] pl-8 pr-2.5 rounded-[4px] flex flex-row items-center text-[12.5px] text-[#1b1b1b]"
                onClick={() => {
                  const paths =
                    selectedItems.length > 0
                      ? selectedItems.map((x) => '"' + x.full + '"').join("\r\n")
                      : '"' + ctxMenu.targetPath + '"';
                  apiPost("/api/copy-text", { text: paths }).then((r) => setStatus((r && r.msg) || ""));
                  setCtxMenu(null);
                }}
              >
                {pt ? "Copiar como caminho" : "Copy as path"}
              </div>

              {ctxMenu.kind !== "drive" && (
                <>
                  <div className="h-[1px] bg-[#e5e7eb] my-1 mx-1" />
                  <div
                    className="h-[28px] pl-8 pr-2.5 rounded-[4px] flex flex-row items-center justify-between text-[12.5px] text-[#1b1b1b]"
                    onClick={() => doCut()}
                  >
                    <span>{t.cut}</span>
                    <span className="text-[11px] text-[#64748b]">Ctrl+X</span>
                  </div>
                  <div
                    className="h-[28px] pl-8 pr-2.5 rounded-[4px] flex flex-row items-center justify-between text-[12.5px] text-[#1b1b1b]"
                    onClick={() => doCopy()}
                  >
                    <span>{t.copy}</span>
                    <span className="text-[11px] text-[#64748b]">Ctrl+C</span>
                  </div>
                  {ctxMenu.kind === "dir" && canPaste && (
                    <div
                      className="h-[28px] pl-8 pr-2.5 rounded-[4px] flex flex-row items-center justify-between text-[12.5px] text-[#1b1b1b]"
                      onClick={() => doPaste(ctxMenu.targetPath)}
                    >
                      <span>{t.paste}</span>
                      <span className="text-[11px] text-[#64748b]">Ctrl+V</span>
                    </div>
                  )}
                  <div className="h-[1px] bg-[#e5e7eb] my-1 mx-1" />
                  <div
                    className="h-[28px] pl-8 pr-2.5 rounded-[4px] flex flex-row items-center justify-between text-[12.5px] text-[#1b1b1b]"
                    onClick={() => doDelete()}
                  >
                    <span>{t.del}</span>
                    <span className="text-[11px] text-[#64748b]">Del</span>
                  </div>
                  {canRename && (
                    <div
                      className="h-[28px] pl-8 pr-2.5 rounded-[4px] flex flex-row items-center justify-between text-[12.5px] text-[#1b1b1b]"
                      onClick={() => startRename(ctxMenu.item)}
                    >
                      <span>{t.rename}</span>
                      <span className="text-[11px] text-[#64748b]">F2</span>
                    </div>
                  )}
                </>
              )}

              <div className="h-[1px] bg-[#e5e7eb] my-1 mx-1" />
              <div
                className="h-[28px] pl-8 pr-2.5 rounded-[4px] flex flex-row items-center text-[12.5px] text-[#1b1b1b]"
                onClick={() => {
                  apiPost("/api/launch", { app: "properties", target: ctxMenu.targetPath });
                  setCtxMenu(null);
                }}
              >
                {t.properties}
              </div>
            </>
          )}
        </div>
      )}

      {/* Submenu Flyout for Right-Click Background Menu (Exibir / Classificar por / Novo) */}
      {ctxMenu && ctxSub && (
        <div
          className="absolute w-[196px] bg-[#ffffff] border border-[#d6dae0] rounded-[8px] p-1.5 flex flex-col gap-0.5"
          style={{
            left: (ctxMenu.x + 264 > 1030 ? ctxMenu.x - 198 : ctxMenu.x + 264) + "px",
            top: (ctxMenu.y + (ctxSub === "new" ? 180 : ctxSub === "sort" ? 30 : 0)) + "px",
          }}
        >
          {ctxSub === "view" &&
            viewMenuItems.map((vm) => (
              <div
                key={vm.id}
                className="h-[28px] px-2.5 rounded-[4px] flex flex-row items-center gap-2 text-[12px] text-[#1b1b1b]"
                onClick={() => {
                  setViewMode(vm.id);
                  setCtxMenu(null);
                  setCtxSub("");
                }}
              >
                <span className="w-[10px] text-[#0078d4]">{viewMode === vm.id ? "\u2022" : ""}</span>
                <span>{vm.label}</span>
              </div>
            ))}
          {ctxSub === "sort" &&
            [
              ["name", t.name],
              ["mtime", t.dateMod],
              ["type", t.type],
              ["size", t.size],
            ].map(([k, lbl]) => (
              <div
                key={k}
                className="h-[28px] px-2.5 rounded-[4px] flex flex-row items-center gap-2 text-[12px] text-[#1b1b1b]"
                onClick={() => {
                  setSortBy(k);
                  setCtxMenu(null);
                  setCtxSub("");
                }}
              >
                <span className="w-[10px] text-[#0078d4]">{sortBy === k ? "\u2022" : ""}</span>
                <span>{lbl}</span>
              </div>
            ))}
          {ctxSub === "new" && (
            <>
              <div className="h-[28px] px-3 rounded-[4px] flex items-center text-[12px] text-[#1b1b1b]" onClick={() => doNew("folder")}>
                {pt ? "Pasta" : "Folder"}
              </div>
              <div className="h-[28px] px-3 rounded-[4px] flex items-center text-[12px] text-[#1b1b1b]" onClick={() => doNew("txt")}>
                {pt ? "Documento de Texto (.txt)" : "Text Document (.txt)"}
              </div>
              <div className="h-[28px] px-3 rounded-[4px] flex items-center text-[12px] text-[#1b1b1b]" onClick={() => doNew("cmd")}>
                Script (.cmd)
              </div>
            </>
          )}
        </div>
      )}

      {/* Command Bar Dropdown Menus (New / Sort / View / More) */}
      {menuOpen === "view" ? (
        <div
          className="absolute w-[224px] bg-[#ffffff] border border-[#d6dae0] rounded-[8px] p-1.5 flex flex-col gap-0.5"
          style={{ top: "130px", left: "420px" }}
        >
          {viewMenuItems.map((vm) => (
            <div
              key={vm.id}
              className="h-[30px] pl-2.5 pr-3 rounded-[4px] flex flex-row items-center gap-3 text-[12.5px] text-[#1b1b1b]"
              onClick={() => {
                setViewMode(vm.id);
                setMenuOpen("");
              }}
            >
              <span className="w-[10px] text-[12px] text-[#334155]">
                {viewMode === vm.id ? "\u2022" : ""}
              </span>
              <img src={vm.icon} className="w-[16px] h-[16px] shrink-0" />
              <span>{vm.label}</span>
            </div>
          ))}
          <div className="h-[1px] bg-[#e5e7eb] my-1 mx-1" />
          <div
            className="h-[30px] pl-2.5 pr-3 rounded-[4px] flex flex-row items-center gap-3 text-[12.5px] text-[#1b1b1b]"
            onClick={() => {
              setShowDetails(!showDetails);
              setMenuOpen("");
            }}
          >
            <span className="w-[10px] text-[12px] text-[#334155]">
              {showDetails ? "\u2022" : ""}
            </span>
            <img src={SVG.expDetails} className="w-[16px] h-[16px] shrink-0" />
            <span>{t.vDetailsPane}</span>
          </div>
          <div
            className="h-[30px] pl-2.5 pr-3 rounded-[4px] flex flex-row items-center gap-3 text-[12.5px] text-[#1b1b1b]"
            onClick={() => {
              setShowDetails(!showDetails);
              setMenuOpen("");
            }}
          >
            <span className="w-[10px]" />
            <img src={SVG.panePreview} className="w-[16px] h-[16px] shrink-0" />
            <span>{t.vPreviewPane}</span>
          </div>
          <div className="h-[1px] bg-[#e5e7eb] my-1 mx-1" />
          <div
            className="h-[30px] pl-8 pr-3 rounded-[4px] flex flex-row items-center justify-between text-[12.5px] text-[#1b1b1b]"
            onClick={() => {
              setShowHidden(!showHidden);
              setMenuOpen("");
            }}
          >
            <span>{t.vShow + (showHidden ? " (\u2713)" : "")}</span>
            <img src={SVG.chevRight} className="w-[10px] h-[10px]" />
          </div>
        </div>
      ) : menuOpen ? (
        <div
          className="absolute w-[200px] bg-[#ffffff] border border-[#d6dae0] rounded-[8px] p-1 flex flex-col gap-0.5"
          style={{
            top: "130px",
            left: menuOpen === "sort" ? "330px" : menuOpen === "more" ? "510px" : "16px",
          }}
        >
          {menuOpen === "new" && (
            <>
              <div className="px-3 py-1.5 rounded-[4px] text-[12px] text-[#1b1b1b]" onClick={() => doNew("folder")}>
                {pt ? "Nova Pasta" : "New Folder"}
              </div>
              <div className="px-3 py-1.5 rounded-[4px] text-[12px] text-[#1b1b1b]" onClick={() => doNew("txt")}>
                {pt ? "Documento de Texto (.txt)" : "Text Document (.txt)"}
              </div>
              <div className="px-3 py-1.5 rounded-[4px] text-[12px] text-[#1b1b1b]" onClick={() => doNew("cmd")}>
                Script (.cmd)
              </div>
            </>
          )}
          {menuOpen === "sort" && (
            <>
              <div className="px-3 py-1.5 rounded-[4px] text-[12px] text-[#1b1b1b]" onClick={() => { setSortBy("name"); setMenuOpen(""); }}>
                {t.name}
              </div>
              <div className="px-3 py-1.5 rounded-[4px] text-[12px] text-[#1b1b1b]" onClick={() => { setSortBy("mtime"); setMenuOpen(""); }}>
                {t.dateMod}
              </div>
              <div className="px-3 py-1.5 rounded-[4px] text-[12px] text-[#1b1b1b]" onClick={() => { setSortBy("type"); setMenuOpen(""); }}>
                {t.type}
              </div>
              <div className="px-3 py-1.5 rounded-[4px] text-[12px] text-[#1b1b1b]" onClick={() => { setSortBy("size"); setMenuOpen(""); }}>
                {t.size}
              </div>
            </>
          )}
          {menuOpen === "more" && (
            <>
              <div className="px-3 py-1.5 rounded-[4px] text-[12px] text-[#1b1b1b]" onClick={() => { apiPost("/api/launch", { app: "cmd", target: canMod ? curTab.path : prof }); setMenuOpen(""); }}>
                {pt ? "Abrir Terminal aqui" : "Open Terminal here"}
              </div>
              <div className="px-3 py-1.5 rounded-[4px] text-[12px] text-[#1b1b1b]" onClick={() => { apiPost("/api/launch", { app: "powershell", target: canMod ? curTab.path : prof }); setMenuOpen(""); }}>
                {pt ? "Abrir PowerShell aqui" : "Open PowerShell here"}
              </div>
            </>
          )}
        </div>
      ) : null}
    </div>
  );
}
