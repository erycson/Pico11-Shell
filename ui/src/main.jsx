import { apiPost } from "./api";
import { ExplorerWindow } from "./components/Explorer";
import { SettingsWindow } from "./components/Settings";
import { StartMenu } from "./components/StartMenu";
import { QuickSettingsFlyout, Taskbar } from "./components/Taskbar";

function Shell() {
  const [sys, setSys] = React.useState({
    user: "Administrador",
    displayName: "",
    email: "",
    avatar: "",
    productName: "System Product Name",
    netName: "Ethernet",
    host: "PICO11-PC",
    profile: "C:\\Users\\Administrador",
    lang: "pt",
    usedRamMB: 175,
    totalRamMB: 1024,
    ramPct: 17,
    selfWsMB: 6.0,
    hasEdge: false,
    hasChrome: false,
    hasDefender: false,
    screenW: 1920,
    screenH: 1080,
    drives: [{ path: "C:\\", label: "Disco Local (C:)", freeGB: 20, totalGB: 64, icon: "" }],
    icons: {},
  });

  const [deskColor, setDeskColor] = React.useState("#263039");
  const [activeWin, setActiveWin] = React.useState(globalThis.__PICO_INIT_WIN__ || "");
  const [startOpen, setStartOpen] = React.useState(Boolean(globalThis.__PICO_INIT_START__));
  const [allAppsMode, setAllAppsMode] = React.useState(false);
  const [startQuery, setStartQuery] = React.useState(globalThis.__PICO_START_QUERY__ || "");
  const [powerOpen, setPowerOpen] = React.useState(false);
  const [quickOpen, setQuickOpen] = React.useState(false);
  const [installedApps, setInstalledApps] = React.useState([]);
  const [recentFiles, setRecentFiles] = React.useState([]);
  const [clock, setClock] = React.useState({ hm: "12:00", dmy: "06/12/2026" });

  React.useEffect(() => {
    function updateClock() {
      const now = new Date();
      const pad = (n) => (n < 10 ? "0" + n : "" + n);
      const hm = pad(now.getHours()) + ":" + pad(now.getMinutes());
      const dmy = pad(now.getDate()) + "/" + pad(now.getMonth() + 1) + "/" + now.getFullYear();
      setClock((prev) => (prev.hm === hm && prev.dmy === dmy ? prev : { hm, dmy }));
    }
    function loadHeavyOnce() {
      apiPost("/api/sysinfo", {})
        .then((d) => d && d.totalRamMB && setSys(d))
        .catch(() => {});
      apiPost("/api/apps", {})
        .then((d) => d && d.apps && setInstalledApps(d.apps))
        .catch(() => {});
      apiPost("/api/recent", {})
        .then((d) => d && d.files && setRecentFiles(d.files))
        .catch(() => {});
    }
    updateClock();
    loadHeavyOnce();
    // Single follow-up refresh after background shell:AppsFolder discovery completes (never repeat every 3s!)
    const tFast = setTimeout(() => {
      apiPost("/api/apps", {})
        .then((d) => d && d.apps && setInstalledApps(d.apps))
        .catch(() => {});
    }, 1800);
    // Ultra-lightweight clock & RAM tick (80 bytes, zero icons, zero re-render if minute unchanged!)
    const id = setInterval(() => {
      updateClock();
      apiPost("/api/sysstats", {})
        .then((st) => {
          if (!st || !st.totalRamMB) return;
          setSys((prev) =>
            prev.usedRamMB === st.usedRamMB && prev.ramPct === st.ramPct
              ? prev
              : { ...prev, ...st }
          );
        })
        .catch(() => {});
    }, 5000);
    return () => {
      clearTimeout(tFast);
      clearInterval(id);
    };
  }, []);

  function openWin(w) {
    setStartOpen(false);
    setQuickOpen(false);
    setPowerOpen(false);
    setActiveWin(activeWin === w ? "" : w);
  }

  function launchApp(app, target) {
    setStartOpen(false);
    setQuickOpen(false);
    setPowerOpen(false);
    apiPost("/api/launch", target ? { app, target } : { app });
  }

  function runAppEntry(a) {
    if (!a) return;
    if (a.target === "explorer_internal") openWin("explorer");
    else if (a.target === "settings_internal") openWin("settings");
    else if (a.kind === "builtin") launchApp(a.target);
    else launchApp("appsfolder", a.target);
  }

  return (
    <div className="w-full h-full flex flex-col" style={{ backgroundColor: deskColor }}>
      {/* Desktop Workspace */}
      <div
        className={
          startOpen
            ? "w-full flex-1 flex flex-col items-center justify-end pb-[12px]"
            : "w-full flex-1 flex items-center justify-center"
        }
        onClick={() => {
          if (startOpen) setStartOpen(false);
          if (quickOpen) setQuickOpen(false);
          if (powerOpen) setPowerOpen(false);
        }}
      >
        {!startOpen && activeWin === "explorer" && (
          <ExplorerWindow sys={sys} onClose={() => setActiveWin("")} />
        )}
        {!startOpen && activeWin === "settings" && (
          <SettingsWindow
            sys={sys}
            deskColor={deskColor}
            setDeskColor={setDeskColor}
            installedApps={installedApps}
            onClose={() => setActiveWin("")}
          />
        )}
        {startOpen && (
          <StartMenu
            sys={sys}
            installedApps={installedApps}
            recentFiles={recentFiles}
            startQuery={startQuery}
            setStartQuery={setStartQuery}
            powerOpen={powerOpen}
            setPowerOpen={setPowerOpen}
            openWin={openWin}
            launchApp={launchApp}
            runAppEntry={runAppEntry}
          />
        )}
      </div>

      {quickOpen && (
        <QuickSettingsFlyout sys={sys} openWin={openWin} launchApp={launchApp} />
      )}

      <Taskbar
        sys={sys}
        activeWin={activeWin}
        startOpen={startOpen}
        quickOpen={quickOpen}
        clock={clock}
        onToggleStart={() => {
          setQuickOpen(false);
          setAllAppsMode(false);
          setStartOpen(!startOpen);
        }}
        onOpenSearch={() => {
          setQuickOpen(false);
          setAllAppsMode(false);
          setStartOpen(true);
        }}
        onToggleQuick={() => {
          setStartOpen(false);
          setQuickOpen(!quickOpen);
        }}
        openWin={openWin}
        launchApp={launchApp}
      />
    </div>
  );
}

ReactDOM.createRoot(document.getElementById("root")).render(<Shell />);
