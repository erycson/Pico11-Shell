import { SVG } from "../icons";
import { getStr } from "../i18n";
import { WinIcon } from "./Common";

export function QuickSettingsFlyout({ sys, openWin, launchApp }) {
  const t = getStr(sys);
  return (
    <div
      className="absolute bottom-[58px] right-[12px] w-[320px] bg-[#eff2f9] border border-[#cfd5df] rounded-[10px] p-4 flex flex-col gap-3"
      onClick={(e) => e && e.stopPropagation && e.stopPropagation()}
    >
      <div className="flex flex-row gap-2.5">
        <div
          className="flex-1 h-[46px] rounded-[6px] bg-[#197278] text-[#ffffff] text-[12px] flex items-center justify-center"
          onClick={() => launchApp("ncpa")}
        >
          {sys.netName || "Ethernet"}
        </div>
        <div
          className="flex-1 h-[46px] rounded-[6px] bg-[#fbfbfd] border border-[#e0e3e8] text-[#1b1b1b] text-[12px] flex items-center justify-center"
          onClick={() => launchApp("sndvol")}
        >
          {t.sound}
        </div>
        <div
          className="flex-1 h-[46px] rounded-[6px] bg-[#fbfbfd] border border-[#e0e3e8] text-[#1b1b1b] text-[12px] flex items-center justify-center"
          onClick={() => launchApp("ramtrim")}
        >
          RamTrim
        </div>
      </div>
      <div className="flex flex-row gap-2.5">
        <div
          className="flex-1 h-[42px] rounded-[6px] bg-[#fbfbfd] border border-[#e0e3e8] text-[#1b1b1b] text-[12px] flex items-center justify-center"
          onClick={() => openWin("settings")}
        >
          {t.settings}
        </div>
        <div
          className="flex-1 h-[42px] rounded-[6px] bg-[#fbfbfd] border border-[#e0e3e8] text-[#1b1b1b] text-[12px] flex items-center justify-center"
          onClick={() => launchApp("taskmgr")}
        >
          Task Manager
        </div>
        <div
          className="flex-1 h-[42px] rounded-[6px] bg-[#fbfbfd] border border-[#e0e3e8] text-[#1b1b1b] text-[12px] flex items-center justify-center"
          onClick={() => launchApp("lock")}
        >
          {t.lock}
        </div>
      </div>
    </div>
  );
}

export function Taskbar({
  sys,
  activeWin,
  startOpen,
  quickOpen,
  clock,
  onToggleStart,
  onOpenSearch,
  onToggleQuick,
  openWin,
  launchApp,
}) {
  const t = getStr(sys);

  return (
    <div className="w-full h-[48px] shrink-0 bg-[#d5e2f7] border-t border-[#c4d1e7] flex flex-row items-center justify-between">
      <div className="w-[150px] shrink-0" />

      <div className="flex flex-row items-center gap-[5px]">
        <div
          className="w-[40px] h-[40px] rounded-[5px] flex items-center justify-center"
          onClick={onToggleStart}
        >
          <img src={SVG.winStart} className="w-[22px] h-[22px]" />
        </div>

        <div
          className="w-[218px] h-[30px] rounded-full bg-[#f3f7fe] border border-[#c6d3e6] pl-3 pr-3 flex flex-row items-center gap-2.5 mr-1"
          onClick={onOpenSearch}
        >
          <img src={SVG.searchDark} className="w-[15px] h-[15px] shrink-0" />
          <span className="text-[13.5px] text-[#535a66]">{t.searchShort}</span>
        </div>

        <div
          className="w-[40px] h-[40px] rounded-[5px] flex items-center justify-center"
          onClick={onToggleStart}
        >
          <img src={SVG.taskView} className="w-[23px] h-[23px]" />
        </div>

        <div
          className={
            activeWin === "explorer"
              ? "w-[40px] h-[40px] rounded-[5px] bg-[#ecedf4] border border-[#dfe3ec] flex flex-col items-center justify-end pb-[2px] gap-[4px]"
              : "w-[40px] h-[40px] rounded-[5px] flex flex-col items-center justify-end pb-[2px] gap-[4px]"
          }
          onClick={() => openWin("explorer")}
        >
          <WinIcon src={sys.icons && sys.icons.explorer} size={24} />
          <div
            className={
              activeWin === "explorer"
                ? "w-[16px] h-[3px] rounded-full bg-[#258292]"
                : "w-[6px] h-[3px] rounded-full bg-[#757d8a]"
            }
          />
        </div>

        {(sys.hasChrome || sys.hasEdge) && (
          <div
            className="w-[40px] h-[40px] rounded-[5px] flex flex-col items-center justify-end pb-[2px] gap-[4px]"
            onClick={() => launchApp(sys.hasChrome ? "chrome" : "edge")}
          >
            <WinIcon src={sys.icons && sys.icons.browser} size={24} />
            <div className="w-[6px] h-[3px] rounded-full bg-[#757d8a]" />
          </div>
        )}

        <div
          className="w-[40px] h-[40px] rounded-[5px] flex flex-col items-center justify-center"
          onClick={() => launchApp("cmd")}
        >
          <WinIcon src={sys.icons && sys.icons.terminal} size={24} />
        </div>

        <div
          className="w-[40px] h-[40px] rounded-[5px] flex flex-col items-center justify-center"
          onClick={() => launchApp("taskmgr")}
        >
          <WinIcon src={sys.icons && sys.icons.taskmgr} size={24} />
        </div>

        <div
          className={
            activeWin === "settings"
              ? "w-[40px] h-[40px] rounded-[5px] bg-[#ecedf4] border border-[#dfe3ec] flex flex-col items-center justify-end pb-[2px] gap-[4px]"
              : "w-[40px] h-[40px] rounded-[5px] flex flex-col items-center justify-end pb-[2px] gap-[4px]"
          }
          onClick={() => openWin("settings")}
        >
          <WinIcon src={sys.icons && sys.icons.settings} size={24} />
          <div
            className={
              activeWin === "settings"
                ? "w-[16px] h-[3px] rounded-full bg-[#258292]"
                : "w-[6px] h-[3px] rounded-full bg-[#757d8a]"
            }
          />
        </div>
      </div>

      <div className="w-[150px] shrink-0 pr-3.5 flex flex-row items-center justify-end gap-3">
        <div
          className="h-[34px] px-2 rounded-[5px] flex flex-row items-center gap-2"
          onClick={onToggleQuick}
        >
          <img src={SVG.trayNet} className="w-[16px] h-[16px]" />
          <img src={SVG.trayVol} className="w-[16px] h-[16px]" />
        </div>
        <div
          className="flex flex-col items-end justify-center"
          onClick={() => launchApp("timedate")}
        >
          <div className="text-[12px] text-[#1b1b1b]">{clock.hm}</div>
          <div className="text-[11.5px] text-[#334155]">{clock.dmy}</div>
        </div>
      </div>
    </div>
  );
}
