import { apiPost, THEMES } from "../api";
import { getStr, isPtLang } from "../i18n";
import { SVG } from "../icons";
import { SettingsCardRow, WindowControls, WinToggle } from "./Common";

export function SettingsWindow({ sys, deskColor, setDeskColor, installedApps, onClose }) {
  const t = getStr(sys);
  const pt = isPtLang(sys);
  const [cat, setCat] = React.useState(globalThis.__PICO_INIT_CAT__ || "home");
  const [q, setQ] = React.useState("");
  const [ramTrimAuto, setRamTrimAuto] = React.useState(true);
  const [hotspot, setHotspot] = React.useState(false);
  const [airplane, setAirplane] = React.useState(false);
  const [getLatestUpd, setGetLatestUpd] = React.useState(false);

  const cats = [
    { id: "home", label: t.home, icon: SVG.navHome },
    { id: "system", label: t.system, icon: SVG.navSystem },
    { id: "bt", label: t.btDevices, icon: SVG.navBt },
    { id: "net", label: t.netInternet, icon: SVG.navNet },
    { id: "personalize", label: t.personalize, icon: SVG.navPers },
    { id: "apps", label: t.apps, icon: SVG.navApps },
    { id: "accounts", label: t.accounts, icon: SVG.navAcc },
    { id: "time", label: t.timeLang, icon: SVG.navTime },
    { id: "gaming", label: t.gaming, icon: SVG.navGame },
    { id: "access", label: t.access, icon: SVG.navAccs },
    { id: "privacy", label: t.privacy, icon: SVG.navPriv },
    { id: "update", label: t.winUpdate, icon: SVG.navUpd },
  ];

  const dispName = sys.displayName || sys.user || "Administrator";
  const subEmail = sys.email || t.localAccount;
  const cDrive = (sys.drives && sys.drives[0]) || { freeGB: 20, totalGB: 64 };

  const deviceHero = (
    <div className="w-[684px] flex flex-row items-center justify-between py-2 mb-3">
      <div className="flex flex-row items-center gap-4">
        <div className="w-[112px] h-[58px] rounded-[5px] border-[3px] border-[#111111] overflow-hidden flex items-center justify-center bg-[#cfe4ff]">
          <img src={SVG.bloomThumb} className="w-[106px] h-[52px]" />
        </div>
        <div className="flex flex-col gap-0.5">
          <div className="text-[16px] font-semibold text-[#1b1b1b]">{sys.host || "PC"}</div>
          <div className="text-[12px] text-[#5c5c5c]">{sys.productName || "System Product Name"}</div>
          <div
            className="text-[12px] text-[#197278]"
            onClick={() => apiPost("/api/launch", { app: "sysdm" })}
          >
            {t.rename}
          </div>
        </div>
      </div>

      <div className="flex flex-col gap-3 pr-2">
        <div className="flex flex-row items-center gap-3" onClick={() => setCat("net")}>
          <img src={SVG.icBlueNet} className="w-[20px] h-[20px]" />
          <div className="flex flex-col">
            <div className="text-[12.5px] font-semibold text-[#1b1b1b]">{sys.netName || "Ethernet"}</div>
            <div className="text-[11.5px] text-[#5c5c5c]">{t.connected}</div>
          </div>
        </div>
        <div className="flex flex-row items-center gap-3" onClick={() => setCat("update")}>
          <img src={SVG.navUpd} className="w-[20px] h-[20px]" />
          <div className="flex flex-col">
            <div className="text-[12.5px] font-semibold text-[#1b1b1b]">Windows Update</div>
            <div className="text-[11.5px] text-[#5c5c5c]">{t.lastChecked}</div>
          </div>
        </div>
      </div>
    </div>
  );

  return (
    <div className="w-[1024px] h-[740px] bg-[#eff2f9] rounded-[8px] border border-[#cfd5df] flex flex-col overflow-hidden">
      {/* Top Bar */}
      <div className="h-[44px] shrink-0 pl-3 pr-0 flex flex-row items-center justify-between">
        <div
          className="w-[220px] flex flex-row items-center gap-3 pl-1"
          onClick={() => setCat("home")}
        >
          <img src={SVG.backArrow} className="w-[14px] h-[14px]" />
          <span className="text-[12px] text-[#1b1b1b]">{t.settings}</span>
        </div>

        <div className="w-[460px] h-[32px] bg-[#fbfbfd] border border-[#e3e5ea] rounded-full pl-3.5 pr-3.5 flex flex-row items-center gap-2.5">
          <img src={SVG.searchGray} className="w-[14px] h-[14px] shrink-0" />
          <input
            id="set-search"
            className="w-[400px] h-[24px] bg-[#fbfbfd] text-[12.5px] text-[#1b1b1b]"
            value={q}
            placeholder={t.findSetting}
            onChange={(e) => setQ(e.target.value)}
          />
        </div>

        <WindowControls onClose={onClose} />
      </div>

      {/* Body */}
      <div className="h-[694px] shrink-0 flex flex-row">
        {/* Left Sidebar */}
        <div className="w-[268px] shrink-0 pl-4 pr-3 pt-2 pb-4 flex flex-col gap-0.5">
          <div
            className="flex flex-row items-center gap-3.5 mb-3.5 pl-1"
            onClick={() => setCat("accounts")}
          >
            <img
              src={sys.avatar || SVG.userFallback}
              className="w-[56px] h-[56px] rounded-full shrink-0"
            />
            <div className="flex flex-col">
              <div className="text-[13.5px] font-semibold text-[#1b1b1b]">{dispName}</div>
              <div className="text-[11.5px] text-[#5c5c5c]">{subEmail}</div>
            </div>
          </div>

          {cats.map((c) => (
            <div
              key={c.id}
              className={
                cat === c.id
                  ? "h-[36px] px-2 rounded-[5px] bg-[#e5e9f0] flex flex-row items-center gap-3 text-[13px] text-[#1b1b1b]"
                  : "h-[36px] px-2 rounded-[5px] flex flex-row items-center gap-3 text-[13px] text-[#1b1b1b]"
              }
              onClick={() => setCat(c.id)}
            >
              {cat === c.id ? (
                <div className="w-[3px] h-[16px] rounded-full bg-[#197278]" />
              ) : (
                <div className="w-[3px] h-[16px]" />
              )}
              <img src={c.icon} className="w-[18px] h-[18px] shrink-0" />
              <span>{c.label}</span>
            </div>
          ))}
        </div>

        {/* Main Content */}
        <Ract.ScrollView
          id="set-scroll"
          className="w-[754px] h-[690px] overflow-hidden pl-5 pr-6 pt-1 pb-6 flex flex-col"
        >
          {cat === "home" && (
            <div className="flex flex-col">
              <div className="text-[28px] font-semibold text-[#1b1b1b] mb-3">{t.home}</div>
              {deviceHero}

              <div className="w-[684px] bg-[#fbfbfd] border border-[#e5e7eb] rounded-[6px] flex flex-col mb-3">
                <div className="pl-5 pr-5 pt-4 pb-3 flex flex-col gap-0.5">
                  <div className="text-[15px] font-semibold text-[#1b1b1b]">{t.recSettings}</div>
                  <div className="text-[12px] text-[#5c5c5c]">{t.recSub}</div>
                </div>
                {[
                  { ic: SVG.icLang, lbl: t.langRegion, act: () => apiPost("/api/launch", { app: "intl" }) },
                  { ic: SVG.icPower, lbl: t.power, act: () => setCat("system") },
                  { ic: SVG.icDisplay, lbl: t.display, act: () => setCat("system") },
                  { ic: SVG.icSound, lbl: t.sound, act: () => apiPost("/api/launch", { app: "sndvol" }) },
                ].map((r, idx) => (
                  <div
                    key={idx}
                    className="w-[644px] h-[52px] border-t border-[#efefef] pl-5 pr-5 flex flex-row items-center justify-between"
                    onClick={r.act}
                  >
                    <div className="flex flex-row items-center gap-4">
                      <img src={r.ic} className="w-[18px] h-[18px]" />
                      <span className="text-[13px] text-[#1b1b1b]">{r.lbl}</span>
                    </div>
                    <img src={SVG.chevRight} className="w-[12px] h-[12px]" />
                  </div>
                ))}
              </div>

              <div className="w-[684px] bg-[#fbfbfd] border border-[#e5e7eb] rounded-[6px] flex flex-col">
                <div className="pl-5 pr-5 pt-4 pb-3 flex flex-col gap-0.5">
                  <div className="text-[15px] font-semibold text-[#1b1b1b]">
                    {pt ? "Mem\u00f3ria e Desempenho" : "Memory & Performance"}
                  </div>
                  <div className="text-[12px] text-[#5c5c5c]">
                    {(pt ? "Em uso: " : "In use: ") +
                      sys.usedRamMB +
                      " / " +
                      sys.totalRamMB +
                      " MB (" +
                      sys.ramPct +
                      "%) \u2022 PicoShell: " +
                      sys.selfWsMB +
                      " MB WS"}
                  </div>
                </div>
                <div className="w-[644px] h-[54px] border-t border-[#efefef] pl-5 pr-5 flex flex-row items-center justify-between">
                  <div className="flex flex-row items-center gap-4">
                    <img src={SVG.icStorage} className="w-[18px] h-[18px]" />
                    <div className="flex flex-col">
                      <span className="text-[13px] text-[#1b1b1b]">RamTrim</span>
                      <span className="text-[11.5px] text-[#5c5c5c]">
                        {pt
                          ? "Otimiza\u00e7\u00e3o autom\u00e1tica de Working Set em segundo plano"
                          : "Automatic background working-set optimization"}
                      </span>
                    </div>
                  </div>
                  <WinToggle
                    value={ramTrimAuto}
                    labelOff={t.off}
                    labelOn={t.on}
                    onToggle={() => {
                      setRamTrimAuto(!ramTrimAuto);
                      apiPost("/api/launch", { app: "ramtrim" });
                    }}
                  />
                </div>
              </div>
            </div>
          )}

          {cat === "system" && (
            <div className="flex flex-col">
              <div className="text-[28px] font-semibold text-[#1b1b1b] mb-3">{t.system}</div>
              {deviceHero}
              <div className="flex flex-col gap-[4px]">
                <SettingsCardRow
                  icon={SVG.icDisplay}
                  title={t.display}
                  subtitle={
                    pt
                      ? `Monitores, brilho, luz noturna, perfil de exibi\u00e7\u00e3o (${sys.screenW}\u00d7${sys.screenH})`
                      : `Monitors, brightness, night light, display profile (${sys.screenW}\u00d7${sys.screenH})`
                  }
                  onClick={() => setCat("personalize")}
                />
                <SettingsCardRow
                  icon={SVG.icSound}
                  title={t.sound}
                  subtitle={
                    pt
                      ? "N\u00edveis de volume, sa\u00edda, entrada, dispositivos de som"
                      : "Volume levels, output, input, sound devices"
                  }
                  onClick={() => apiPost("/api/launch", { app: "sndvol" })}
                />
                <SettingsCardRow
                  icon={SVG.icBell}
                  title={pt ? "Notifica\u00e7\u00f5es" : "Notifications"}
                  subtitle={
                    pt
                      ? "Alertas de aplicativos e do sistema, n\u00e3o incomodar"
                      : "Alerts from apps and system, do not disturb"
                  }
                />
                <SettingsCardRow
                  icon={SVG.icFocus}
                  title={pt ? "Foco" : "Focus"}
                  subtitle={pt ? "Reduza as distra\u00e7\u00f5es" : "Reduce distractions"}
                />
                <SettingsCardRow
                  icon={SVG.icPower}
                  title={t.power}
                  subtitle={
                    pt
                      ? "Tela e suspens\u00e3o, modo de energia, economia de energia"
                      : "Screen and sleep, power mode, energy saver"
                  }
                  onClick={() => apiPost("/api/launch", { app: "powercfg" })}
                />
                <SettingsCardRow
                  icon={SVG.icStorage}
                  title={pt ? "Armazenamento" : "Storage"}
                  subtitle={
                    pt
                      ? `${cDrive.freeGB.toFixed(1)} GB livres de ${cDrive.totalGB.toFixed(1)} GB em C:`
                      : `${cDrive.freeGB.toFixed(1)} GB free of ${cDrive.totalGB.toFixed(1)} GB on C:`
                  }
                />
                <SettingsCardRow
                  icon={SVG.icMulti}
                  title={pt ? "Multitarefas" : "Multitasking"}
                  subtitle={
                    pt
                      ? "Ajustar janelas, \u00e1reas de trabalho, mudan\u00e7a de tarefas"
                      : "Snap windows, desktops, task switching"
                  }
                />
                <SettingsCardRow
                  icon={SVG.icAdv}
                  title={pt ? "Avan\u00e7ado" : "Advanced"}
                  subtitle={
                    pt
                      ? "Desempenho, otimiza\u00e7\u00e3o RamTrim e propriedades do sistema"
                      : "Performance, RamTrim optimization, system properties"
                  }
                  onClick={() => apiPost("/api/launch", { app: "sysdm" })}
                />
              </div>
            </div>
          )}

          {cat === "net" && (
            <div className="flex flex-col">
              <div className="text-[28px] font-semibold text-[#1b1b1b] mb-4">{t.netInternet}</div>
              <div className="w-[684px] flex flex-row items-center justify-between mb-5">
                <div className="flex flex-row items-center gap-4">
                  <img src={SVG.icEthHero} className="w-[72px] h-[64px]" />
                  <div className="flex flex-col gap-0.5">
                    <div className="text-[16px] font-semibold text-[#1b1b1b]">Ethernet</div>
                    <div className="text-[15px] font-semibold text-[#1b1b1b]">
                      ({sys.netName || "Ethernet"})
                    </div>
                    <div className="text-[12px] text-[#197278]">{"\u25cf " + t.connected}</div>
                  </div>
                </div>
                <div className="flex flex-row items-center gap-8 pr-4">
                  <div className="flex flex-col">
                    <div className="text-[13px] font-semibold text-[#1b1b1b]">
                      {pt ? "Propriedades" : "Properties"}
                    </div>
                    <div className="text-[12px] text-[#5c5c5c]">
                      {pt ? "Rede privada" : "Private network"}
                    </div>
                  </div>
                  <div className="flex flex-col">
                    <div className="text-[13px] font-semibold text-[#1b1b1b]">
                      {pt ? "Adaptadores" : "Adapters"}
                    </div>
                    <div className="text-[12px] text-[#5c5c5c]">IPv4 / DNS</div>
                  </div>
                </div>
              </div>
              <div className="flex flex-col gap-[4px]">
                <SettingsCardRow
                  icon={SVG.trayNet}
                  title="Ethernet"
                  subtitle={
                    pt
                      ? "Autentica\u00e7\u00e3o, configura\u00e7\u00f5es de IP e DNS"
                      : "Authentication, IP and DNS settings"
                  }
                  onClick={() => apiPost("/api/launch", { app: "ncpa" })}
                />
                <SettingsCardRow
                  icon={SVG.icLock}
                  title="VPN"
                  subtitle={pt ? "Adicionar, conectar, gerenciar" : "Add, connect, manage"}
                  onClick={() => apiPost("/api/launch", { app: "ncpa" })}
                />
                <SettingsCardRow
                  icon={SVG.icShare}
                  title={pt ? "Hotspot m\u00f3vel" : "Mobile hotspot"}
                  subtitle={pt ? "Compartilhar sua conex\u00e3o com a Internet" : "Share your internet connection"}
                  right={
                    <WinToggle
                      value={hotspot}
                      labelOff={t.off}
                      labelOn={t.on}
                      onToggle={() => setHotspot(!hotspot)}
                    />
                  }
                />
                <SettingsCardRow
                  icon={SVG.icFocus}
                  title={pt ? "Modo avi\u00e3o" : "Airplane mode"}
                  subtitle={pt ? "Parar a comunica\u00e7\u00e3o sem fio" : "Stop all wireless communication"}
                  right={
                    <WinToggle
                      value={airplane}
                      labelOff={t.off}
                      labelOn={t.on}
                      onToggle={() => setAirplane(!airplane)}
                    />
                  }
                />
                <SettingsCardRow
                  icon={SVG.icAdv}
                  title={pt ? "Configura\u00e7\u00f5es avan\u00e7adas de rede" : "Advanced network settings"}
                  subtitle={pt ? "Exibir todos os adaptadores de rede (ncpa.cpl)" : "View all network adapters (ncpa.cpl)"}
                  onClick={() => apiPost("/api/launch", { app: "ncpa" })}
                />
              </div>
            </div>
          )}

          {cat === "personalize" && (
            <div className="flex flex-col">
              <div className="text-[28px] font-semibold text-[#1b1b1b] mb-3">{t.personalize}</div>
              <div
                className="w-[236px] h-[112px] rounded-[8px] border-[5px] border-[#111111] p-3 flex flex-row items-center justify-end mb-4"
                style={{ backgroundColor: deskColor }}
              >
                <div className="w-[96px] h-[60px] rounded-[4px] bg-[#f1f5f9] p-2 flex flex-col justify-end items-end">
                  <div className="w-[24px] h-[8px] rounded-[2px] bg-[#197278]" />
                </div>
              </div>

              <div className="text-[13.5px] font-semibold text-[#1b1b1b] mb-2.5">{t.selectTheme}</div>
              <div className="flex flex-col gap-2.5 mb-5">
                {[0, 3].map((rStart) => (
                  <div key={rStart} className="flex flex-row gap-2.5">
                    {THEMES.slice(rStart, rStart + 3).map((th) => (
                      <div
                        key={th.name}
                        className={
                          deskColor === th.color
                            ? "w-[112px] h-[72px] rounded-[6px] border-2 border-[#197278] p-2 flex flex-row items-end justify-end"
                            : "w-[112px] h-[72px] rounded-[6px] border border-[#cbd5e1] p-2 flex flex-row items-end justify-end"
                        }
                        style={{ backgroundColor: th.color }}
                        onClick={() => setDeskColor(th.color)}
                      >
                        <div
                          className="w-[44px] h-[32px] rounded-[4px] p-1.5 flex flex-row items-end justify-center"
                          style={{ backgroundColor: th.winBg }}
                        >
                          <div className="w-[22px] h-[6px] rounded-[2px]" style={{ backgroundColor: th.pill }} />
                        </div>
                      </div>
                    ))}
                  </div>
                ))}
              </div>

              <div className="flex flex-col gap-[4px]">
                <SettingsCardRow icon={SVG.icDisplay} title={pt ? "Tela de fundo" : "Background"} subtitle={pt ? "Imagem de tela de fundo, cor s\u00f3lida" : "Background image, solid color"} />
                <SettingsCardRow icon={SVG.icFocus} title={pt ? "Cores" : "Colors"} subtitle={pt ? "Cor de destaque, tema de cor" : "Accent color, color theme"} />
                <SettingsCardRow icon={SVG.icLock} title={t.lockScreen} subtitle={pt ? "Imagens da tela de bloqueio" : "Lock screen images"} />
                <SettingsCardRow icon={SVG.icMulti} title={pt ? "Barra de tarefas" : "Taskbar"} subtitle={pt ? "Comportamentos da barra de tarefas" : "Taskbar behaviors"} />
              </div>
            </div>
          )}

          {cat === "update" && (
            <div className="flex flex-col">
              <div className="text-[28px] font-semibold text-[#1b1b1b] mb-4">Windows Update</div>
              <div className="w-[684px] flex flex-row items-center justify-between mb-6">
                <div className="flex flex-row items-center gap-4">
                  <img src={SVG.icSyncHero} className="w-[56px] h-[56px]" />
                  <div className="flex flex-col gap-0.5">
                    <div className="text-[18px] font-semibold text-[#1b1b1b]">
                      {pt ? "Voc\u00ea est\u00e1 atualizado" : "You're up to date"}
                    </div>
                    <div className="text-[12px] text-[#5c5c5c]">{t.lastChecked}</div>
                  </div>
                </div>
                <div className="h-[32px] px-4 rounded-[4px] bg-[#197278] text-[#ffffff] text-[12.5px] flex items-center justify-center">
                  {pt ? "Verificar se h\u00e1 atualiza\u00e7\u00f5es" : "Check for updates"}
                </div>
              </div>
              <div className="text-[14px] font-semibold text-[#1b1b1b] mb-2.5">
                {pt ? "Mais op\u00e7\u00f5es" : "More options"}
              </div>
              <div className="flex flex-col gap-[4px]">
                <SettingsCardRow
                  icon={SVG.icBell}
                  title={pt ? "Obtenha as atualiza\u00e7\u00f5es mais recentes" : "Get the latest updates as soon as available"}
                  subtitle={pt ? "Pausado por padr\u00e3o no Pico11 para economizar RAM" : "Paused by default on Pico11 to save RAM"}
                  right={
                    <WinToggle
                      value={getLatestUpd}
                      labelOff={t.off}
                      labelOn={t.on}
                      onToggle={() => setGetLatestUpd(!getLatestUpd)}
                    />
                  }
                />
                <SettingsCardRow icon={SVG.icPower} title={pt ? "Pausar atualiza\u00e7\u00f5es" : "Pause updates"} subtitle={pt ? "Gerenciar janela de atualiza\u00e7\u00f5es autom\u00e1ticas" : "Manage automatic update window"} />
                <SettingsCardRow icon={SVG.icAdv} title={pt ? "Op\u00e7\u00f5es avan\u00e7adas" : "Advanced options"} subtitle={pt ? "Otimiza\u00e7\u00e3o de entrega, horas ativas" : "Delivery optimization, active hours"} />
              </div>
            </div>
          )}

          {cat === "apps" && (
            <div className="flex flex-col">
              <div className="text-[28px] font-semibold text-[#1b1b1b] mb-4">{t.apps}</div>
              <div className="flex flex-col gap-[4px]">
                {installedApps.slice(0, 9).map((a, idx) => (
                  <SettingsCardRow
                    key={idx}
                    icon={a.icon || SVG.navApps}
                    title={a.name}
                    subtitle={a.kind === "builtin" ? "Windows System" : "Installed Application"}
                    onClick={() =>
                      a.target !== "explorer_internal" &&
                      (a.kind === "builtin"
                        ? apiPost("/api/launch", { app: a.target })
                        : apiPost("/api/launch", { app: "appsfolder", target: a.target }))
                    }
                  />
                ))}
              </div>
            </div>
          )}

          {cat === "privacy" && (
            <div className="flex flex-col">
              <div className="text-[28px] font-semibold text-[#1b1b1b] mb-4">{t.privacy}</div>
              <div className="flex flex-col gap-[4px]">
                <SettingsCardRow
                  icon={SVG.navPriv}
                  title="Microsoft Defender"
                  subtitle={
                    sys.hasDefender
                      ? pt
                        ? "MpCmdRun.exe ativo \u2014 clique para verifica\u00e7\u00e3o r\u00e1pida"
                        : "MpCmdRun.exe active \u2014 click for quick scan"
                      : pt
                      ? "Desativado neste perfil ISO ultra-leve"
                      : "Disabled in this ultra-light ISO profile"
                  }
                  onClick={() => sys.hasDefender && apiPost("/api/launch", { app: "defender-quick" })}
                />
                <SettingsCardRow
                  icon={SVG.navUpd}
                  title={pt ? "Atualizar defini\u00e7\u00f5es de v\u00edrus" : "Update virus definitions"}
                  subtitle="MpCmdRun.exe -SignatureUpdate"
                  onClick={() => sys.hasDefender && apiPost("/api/launch", { app: "defender-update" })}
                />
                <SettingsCardRow
                  icon={SVG.icLock}
                  title={pt ? "Verifica\u00e7\u00e3o completa" : "Full system scan"}
                  subtitle="MpCmdRun.exe -Scan -ScanType 2"
                  onClick={() => sys.hasDefender && apiPost("/api/launch", { app: "defender-full" })}
                />
              </div>
            </div>
          )}

          {(cat === "bt" || cat === "accounts" || cat === "time" || cat === "gaming" || cat === "access") && (
            <div className="flex flex-col">
              <div className="text-[28px] font-semibold text-[#1b1b1b] mb-4">
                {(cats.find((x) => x.id === cat) || {}).label || ""}
              </div>
              <div className="flex flex-col gap-[4px]">
                {cat === "time" && (
                  <SettingsCardRow
                    icon={SVG.icLang}
                    title={t.langRegion}
                    subtitle="timedate.cpl"
                    onClick={() => apiPost("/api/launch", { app: "timedate" })}
                  />
                )}
                <SettingsCardRow
                  icon={SVG.icAdv}
                  title={pt ? "Abrir no Painel de Controle" : "Open in Control Panel"}
                  subtitle="control.exe"
                  onClick={() => apiPost("/api/launch", { app: "control" })}
                />
              </div>
            </div>
          )}
        </Ract.ScrollView>
      </div>
    </div>
  );
}
