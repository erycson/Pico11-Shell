import { fmtDate, fmtRelTime } from "../api";
import { getStr, isPtLang } from "../i18n";
import { SVG } from "../icons";
import { TwoLineAppLabel, WinIcon } from "./Common";

function CategoryTile({ label, items, onClick }) {
  const top2 = items.slice(0, 2);
  const botLeft = items[2];
  const rest = items.slice(3, 7);

  return (
    <div className="w-[164px] flex flex-col items-center gap-2" onClick={onClick}>
      <div className="w-[164px] h-[134px] rounded-[8px] bg-[#f8f9fb] border border-[#e5e7eb] flex flex-col justify-evenly">
        <div className="flex flex-row items-center justify-evenly">
          {top2.map((a, i) => (
            <WinIcon key={i} src={a && a.icon} size={32} />
          ))}
        </div>
        <div className="flex flex-row items-center justify-evenly">
          {botLeft ? (
            <WinIcon src={botLeft.icon} size={32} />
          ) : (
            <div className="w-[32px] h-[32px]" />
          )}
          {rest.length > 1 ? (
            <div className="w-[32px] h-[32px] flex flex-col justify-between">
              <div className="flex flex-row justify-between">
                {rest.slice(0, 2).map((m, mi) => (
                  <WinIcon key={mi} src={m.icon} size={14} />
                ))}
              </div>
              <div className="flex flex-row justify-between">
                {rest.slice(2, 4).map((m, mi) => (
                  <WinIcon key={mi} src={m.icon} size={14} />
                ))}
              </div>
            </div>
          ) : rest[0] ? (
            <WinIcon src={rest[0].icon} size={32} />
          ) : (
            <div className="w-[32px] h-[32px]" />
          )}
        </div>
      </div>
      <div className="text-[12px] text-[#1b1b1b]">{label}</div>
    </div>
  );
}

function groupAlphabetical(apps) {
  const sorted = [...apps].sort((a, b) =>
    (a.name || "").toLowerCase().localeCompare((b.name || "").toLowerCase())
  );
  const map = {};
  for (const a of sorted) {
    const ch = ((a.name || "#").trim()[0] || "#").toUpperCase();
    const key = /^[A-Z]$/.test(ch) ? ch : "#";
    if (!map[key]) map[key] = [];
    map[key].push(a);
  }
  const keys = Object.keys(map).sort((a, b) => {
    if (a === "#") return -1;
    if (b === "#") return 1;
    return a.localeCompare(b);
  });
  return keys.map((letter) => ({ letter, items: map[letter] }));
}

function buildCategories(apps, t) {
  const defs = [
    { id: "productivity", label: t.catProd },
    { id: "utilities", label: t.catUtil },
    { id: "other", label: t.catOther },
    { id: "dev", label: t.catDev },
    { id: "creative", label: t.catCreative },
    { id: "entertainment", label: t.catEntertain },
    { id: "accessibility", label: t.catAccess },
  ];
  const byId = {};
  for (const d of defs) byId[d.id] = [];
  for (const a of apps) {
    const k = byId[a.category] ? a.category : "other";
    byId[k].push(a);
  }
  const result = defs
    .map((d) => ({ id: d.id, label: d.label, items: byId[d.id] }))
    .filter((c) => c.items.length > 0);
  if (result.length === 0 && apps.length > 0) {
    return [{ id: "other", label: t.catOther, items: apps }];
  }
  return result;
}

export function StartMenu({
  sys,
  installedApps,
  recentFiles,
  startQuery,
  setStartQuery,
  powerOpen,
  setPowerOpen,
  openWin,
  launchApp,
  runAppEntry,
}) {
  const t = getStr(sys);
  const pt = isPtLang(sys);

  // Support CLI preview flags for automated visual verification of every screen
  const initViewMode = globalThis.__PICO_START_VIEW__ || "category"; // "category" | "grid" | "list"
  const initRecentAll = Boolean(globalThis.__PICO_START_RECENT__);
  const initCatModal = globalThis.__PICO_START_CATMODAL__ || "";

  const [viewMode, setViewMode] = React.useState(initViewMode);
  const [viewMenuOpen, setViewMenuOpen] = React.useState(false);
  const [showAllRecent, setShowAllRecent] = React.useState(initRecentAll);
  const [openCatId, setOpenCatId] = React.useState(initCatModal);
  const [searchFilter, setSearchFilter] = React.useState("all");
  const [selSearchIdx, setSelSearchIdx] = React.useState(0);

  const dispName = sys.displayName || sys.user || "Administrator";
  const pinRow1 = installedApps.slice(0, 8);
  const pinRow2 = installedApps.slice(8, 14);
  const categories = React.useMemo(() => buildCategories(installedApps, t), [installedApps, pt]);
  const alphaGroups = React.useMemo(() => groupAlphabetical(installedApps), [installedApps]);

  const activeCategory = React.useMemo(() => {
    if (!openCatId) return null;
    if (openCatId === "__FIRST__") return categories[2] || categories[0] || null;
    return categories.find((c) => c.id === openCatId) || categories[0] || null;
  }, [openCatId, categories]);

  const qLower = startQuery.trim().toLowerCase();

  // Unified search items: apps + recent documents + settings shortcuts
  const searchResults = React.useMemo(() => {
    if (!qLower) return [];
    const out = [];
    if (searchFilter === "all" || searchFilter === "apps") {
      for (const a of installedApps) {
        if ((a.name || "").toLowerCase().includes(qLower)) {
          out.push({
            kind: "app",
            name: a.name,
            sub: t.app,
            location: a.target,
            mtime: 0,
            icon: a.icon,
            raw: a,
          });
        }
      }
    }
    if (searchFilter === "all" || searchFilter === "docs" || searchFilter === "folders") {
      for (const f of recentFiles) {
        if ((f.name || "").toLowerCase().includes(qLower) || (f.folder || "").toLowerCase().includes(qLower)) {
          if (searchFilter === "folders" && !f.isDir) continue;
          if (searchFilter === "docs" && f.isDir) continue;
          out.push({
            kind: f.isDir ? "folder" : "doc",
            name: f.name,
            sub: (f.isDir ? (pt ? "Pasta de arquivos" : "File folder") : t.filterDocs) + " \u00b7 " + fmtRelTime(f.mtime, pt),
            location: f.folder || f.full,
            mtime: f.mtime,
            icon: f.icon,
            raw: f,
          });
        }
      }
    }
    if (searchFilter === "all" || searchFilter === "settings") {
      const cfgItems = [
        { name: t.settings, sub: t.system },
        { name: t.netInternet, sub: t.settings },
        { name: t.personalize, sub: t.settings },
        { name: t.timeLang, sub: t.settings },
        { name: t.display, sub: t.system },
        { name: t.sound, sub: t.system },
      ];
      for (const c of cfgItems) {
        if (c.name.toLowerCase().includes(qLower)) {
          out.push({
            kind: "setting",
            name: c.name,
            sub: c.sub,
            location: t.settings,
            mtime: 0,
            icon: (sys.icons && sys.icons.settings) || "",
            raw: c,
          });
        }
      }
    }
    return out;
  }, [qLower, searchFilter, installedApps, recentFiles, pt, sys]);

  const activeSearchItem = searchResults[selSearchIdx] || searchResults[0] || null;

  function openSearchResult(item) {
    if (!item) return;
    if (item.kind === "app") runAppEntry(item.raw);
    else if (item.kind === "setting") openWin("settings");
    else launchApp("open", item.raw.full);
  }

  const viewLabel =
    viewMode === "grid" ? t.viewGrid : viewMode === "list" ? t.viewList : t.viewCat;

  // Group categories into rows of 4 for Category View
  const catRows = [];
  for (let i = 0; i < categories.length; i += 4) {
    catRows.push(categories.slice(i, i + 4));
  }

  return (
    <div
      className="relative w-[784px] bg-[#f2f3f5] border border-[#d4d7dd] rounded-[12px] flex flex-col overflow-hidden"
      onClick={(e) => {
        if (e && e.stopPropagation) e.stopPropagation();
        if (viewMenuOpen) setViewMenuOpen(false);
      }}
    >
      {/* Top Search Pill (exact 704px outer = 672 + 16 + 16) */}
      <div className="pl-10 pt-6 pb-3 flex flex-col">
        <div className="w-[672px] h-[38px] bg-[#ffffff] border border-[#e0e2e7] rounded-full pl-4 pr-4 flex flex-row items-center gap-3">
          <img src={SVG.searchBlue} className="w-[16px] h-[16px] shrink-0" />
          <input
            id="start-search"
            className="w-[610px] h-[28px] bg-[#ffffff] text-[13.5px] text-[#1b1b1b]"
            value={startQuery}
            placeholder={t.searchStart}
            onChange={(e) => {
              setStartQuery(e.target.value);
              setSelSearchIdx(0);
            }}
          />
        </div>
      </div>

      {/* MODE A: 2-Column Windows 11 Search View (matches media_1796559513235_694ec6da.png) */}
      {qLower ? (
        <div className="h-[562px] pl-8 pr-8 pb-4 flex flex-col gap-3">
          {/* Filter Pills Row */}
          <div className="flex flex-row items-center gap-2 pt-1">
            <div
              className="w-[28px] h-[28px] rounded-[6px] flex items-center justify-center"
              onClick={() => setStartQuery("")}
            >
              <img src={SVG.backArrow} className="w-[14px] h-[14px]" />
            </div>
            {[
              { id: "all", label: t.filterAll },
              { id: "apps", label: t.filterApps },
              { id: "docs", label: t.filterDocs },
              { id: "settings", label: t.filterSettings },
              { id: "folders", label: t.filterFolders },
            ].map((pill) => {
              const active = searchFilter === pill.id;
              return (
                <div
                  key={pill.id}
                  className={
                    active
                      ? "h-[28px] px-3.5 rounded-full bg-[#15657a] text-[#ffffff] text-[12px] font-medium flex items-center justify-center"
                      : "h-[28px] px-3.5 rounded-full bg-[#f8f9fb] border border-[#dce0e6] text-[#1b1b1b] text-[12px] flex items-center justify-center"
                  }
                  onClick={() => {
                    setSearchFilter(pill.id);
                    setSelSearchIdx(0);
                  }}
                >
                  {pill.label}
                </div>
              );
            })}
          </div>

          {/* 2-Column Split: Left Results List + Right Preview/Details Card */}
          <div className="h-[504px] flex flex-row gap-4">
            <Ract.ScrollView id="start-results" className="w-[314px] h-[504px] overflow-hidden flex flex-col gap-1.5">
              {searchResults.length > 0 && (
                <div className="text-[12.5px] font-semibold text-[#1b1b1b] pl-1 pb-0.5">{t.results}</div>
              )}
              {searchResults.slice(0, 14).map((item, idx) => {
                const isSel = idx === selSearchIdx;
                return (
                  <div key={idx} className="flex flex-col gap-1">
                    {idx === 1 && (
                      <div className="text-[12.5px] font-semibold text-[#1b1b1b] pl-1 pt-2 pb-0.5">
                        {item.kind === "app" ? t.filterApps : t.filterDocs}
                      </div>
                    )}
                    <div
                      className={
                        isSel
                          ? "h-[46px] pl-1.5 pr-3 rounded-[6px] bg-[#ffffff] border border-[#e2e5ea] flex flex-row items-center gap-2.5"
                          : "h-[44px] pl-2.5 pr-3 rounded-[6px] flex flex-row items-center gap-3"
                      }
                      onClick={() => {
                        if (isSel) openSearchResult(item);
                        else setSelSearchIdx(idx);
                      }}
                    >
                      {isSel && <div className="w-[3px] h-[18px] rounded-full bg-[#15657a] shrink-0" />}
                      <WinIcon src={item.icon} size={24} />
                      <div className="flex flex-col">
                        <div className="text-[12.5px] font-medium text-[#1b1b1b]">
                          {item.name.length > 28 ? item.name.slice(0, 26) + "..." : item.name}
                        </div>
                        <div className="text-[11px] text-[#5c5c5c]">
                          {item.sub.length > 34 ? item.sub.slice(0, 32) + "..." : item.sub}
                        </div>
                      </div>
                    </div>
                  </div>
                );
              })}
              {searchResults.length === 0 && (
                <div className="text-[12.5px] text-[#5c5c5c] pl-1 pt-3">
                  {pt ? "Nenhum resultado encontrado." : "No results found."}
                </div>
              )}
            </Ract.ScrollView>

            {/* Right Preview/Details Card */}
            <div className="w-[386px] h-[504px] bg-[#f8f9fb] border border-[#e4e6eb] rounded-[8px] pl-5 pr-5 pt-5 pb-5 flex flex-col gap-4">
              {activeSearchItem ? (
                <>
                  <div className="flex flex-col gap-0.5">
                    <div className="text-[14px] font-semibold text-[#1b1b1b]">
                      {activeSearchItem.name}
                    </div>
                    <div className="text-[12px] text-[#5c5c5c]">{activeSearchItem.sub}</div>
                  </div>

                  {/* Large Centered Preview Box */}
                  <div className="w-[346px] h-[112px] rounded-[6px] bg-[#ffffff] border border-[#eceef2] flex items-center justify-center">
                    <WinIcon src={activeSearchItem.icon} size={56} />
                  </div>

                  {/* Action Buttons ("Abrir" + "Opções v") */}
                  <div className="flex flex-row gap-2.5">
                    <div
                      className="w-[116px] h-[34px] rounded-[5px] bg-[#ffffff] border border-[#d6dae0] flex items-center justify-center text-[12.5px] text-[#1b1b1b]"
                      onClick={() => openSearchResult(activeSearchItem)}
                    >
                      {t.openBtn}
                    </div>
                    <div
                      className="w-[116px] h-[34px] rounded-[5px] bg-[#ffffff] border border-[#d6dae0] flex flex-row items-center justify-center gap-1.5 text-[12.5px] text-[#1b1b1b]"
                      onClick={() =>
                        activeSearchItem.kind === "doc" &&
                        launchApp("properties", activeSearchItem.raw.full)
                      }
                    >
                      <span>{t.optionsBtn}</span>
                      <img src={SVG.chevDown} className="w-[9px] h-[9px]" />
                    </div>
                  </div>

                  {/* Details Section */}
                  <div className="flex flex-col gap-3 pt-1">
                    <div className="text-[12.5px] font-semibold text-[#1b1b1b]">{t.details}</div>
                    <div className="flex flex-row gap-3 text-[12px]">
                      <div className="w-[106px] text-[#5c5c5c] shrink-0">{t.locationLbl}</div>
                      <div className="text-[#1b1b1b]">
                        {(activeSearchItem.location || "").length > 34
                          ? activeSearchItem.location.slice(0, 32) + "..."
                          : activeSearchItem.location || "-"}
                      </div>
                    </div>
                    {activeSearchItem.mtime > 0 && (
                      <div className="flex flex-row gap-3 text-[12px]">
                        <div className="w-[106px] text-[#5c5c5c] shrink-0">{t.lastModLbl}</div>
                        <div className="text-[#1b1b1b]">{fmtDate(activeSearchItem.mtime)}</div>
                      </div>
                    )}
                  </div>
                </>
              ) : (
                <div className="text-[12.5px] text-[#5c5c5c]">{t.searchStart}</div>
              )}
            </div>
          </div>
        </div>
      ) : showAllRecent ? (
        /* MODE B: Full Recent View ("Mostrar tudo >" -> media_1796559513231_8806896f.png) */
        <div className="h-[562px] pl-10 pr-10 pb-3 flex flex-col gap-3">
          <div className="w-[704px] flex flex-row items-center justify-between pt-2">
            <div className="text-[14px] font-semibold text-[#1b1b1b]">{t.recent}</div>
            <div
              className="flex flex-row items-center gap-1.5 text-[12.5px] text-[#1b1b1b] px-2 py-1 rounded-[5px]"
              onClick={() => setShowAllRecent(false)}
            >
              <img src={SVG.chevLeft} className="w-[10px] h-[10px]" />
              <span>{t.back}</span>
            </div>
          </div>

          <Ract.ScrollView id="start-recent-all" className="w-[704px] h-[510px] overflow-hidden flex flex-col gap-1">
            {recentFiles.map((f, idx) => (
              <div
                key={idx}
                className="w-[694px] h-[46px] pl-2 pr-2 rounded-[6px] flex flex-row items-center justify-between"
                onClick={() => launchApp("open", f.full)}
              >
                <div className="flex flex-row items-center gap-3.5">
                  <WinIcon src={f.icon} size={28} />
                  <div className="flex flex-col">
                    <div className="text-[12.5px] text-[#1b1b1b]">{f.name}</div>
                    <div className="text-[11px] text-[#636870]">
                      {(f.folder || "").length > 62 ? f.folder.slice(0, 60) + "..." : f.folder}
                    </div>
                  </div>
                </div>
                <div className="text-[11.5px] text-[#636870] shrink-0">
                  {fmtRelTime(f.mtime, pt)}
                </div>
              </div>
            ))}
            {recentFiles.length === 0 && (
              <div className="text-[12.5px] text-[#636870] pt-4">{t.noRecent}</div>
            )}
          </Ract.ScrollView>
        </div>
      ) : (
        /* MODE C: Normal Windows 11 Scrollable Start Menu (Pinned + Recent + All [Category / Grid / List]) */
        <Ract.ScrollView
          id="start-main-scroll"
          className="h-[562px] overflow-hidden pl-10 pr-10 pb-4 flex flex-col gap-4"
        >
          {/* 1. Pinned (8-column Windows 11 grid) */}
          <div className="flex flex-col gap-2">
            <div className="text-[13.5px] font-semibold text-[#1b1b1b] pl-1">{t.pinned}</div>
            <div className="flex flex-col gap-1.5">
              <div className="w-[704px] flex flex-row">
                {pinRow1.map((a, i) => (
                  <div
                    key={"p1-" + i}
                    className="w-[88px] h-[74px] rounded-[6px] flex flex-col items-center justify-start pt-1.5 gap-1.5"
                    onClick={() => runAppEntry(a)}
                  >
                    <WinIcon src={a.icon} size={32} />
                    <TwoLineAppLabel name={a.name} />
                  </div>
                ))}
              </div>
              {pinRow2.length > 0 && (
                <div className="w-[704px] flex flex-row">
                  {pinRow2.map((a, i) => (
                    <div
                      key={"p2-" + i}
                      className="w-[88px] h-[74px] rounded-[6px] flex flex-col items-center justify-start pt-1.5 gap-1.5"
                      onClick={() => runAppEntry(a)}
                    >
                      <WinIcon src={a.icon} size={32} />
                      <TwoLineAppLabel name={a.name} />
                    </div>
                  ))}
                </div>
              )}
            </div>
          </div>

          {/* 2. Recent (3-column x 2-row grid + "Mostrar tudo >") */}
          <div className="flex flex-col gap-2">
            <div className="w-[704px] flex flex-row items-center justify-between pl-1 pr-1">
              <div className="text-[13.5px] font-semibold text-[#1b1b1b]">{t.recent}</div>
              <div
                className="flex flex-row items-center gap-1.5 text-[12px] text-[#374151]"
                onClick={() => setShowAllRecent(true)}
              >
                <span>{t.showAll}</span>
                <img src={SVG.chevRight} className="w-[10px] h-[10px]" />
              </div>
            </div>
            {recentFiles.length > 0 ? (
              <div className="flex flex-col gap-2">
                {[0, 3].map((rStart) =>
                  recentFiles[rStart] ? (
                    <div key={rStart} className="w-[704px] flex flex-row justify-between">
                      {recentFiles.slice(rStart, rStart + 3).map((f, ci) => (
                        <div
                          key={ci}
                          className="w-[226px] h-[42px] px-1.5 rounded-[6px] flex flex-row items-center gap-3"
                          onClick={() => launchApp("open", f.full)}
                        >
                          <WinIcon src={f.icon} size={28} />
                          <div className="flex flex-col">
                            <div className="text-[12px] text-[#1b1b1b]">
                              {f.name.length > 22 ? f.name.slice(0, 20) + "..." : f.name}
                            </div>
                            <div className="text-[11px] text-[#636870]">
                              {fmtRelTime(f.mtime, pt)}
                            </div>
                          </div>
                        </div>
                      ))}
                    </div>
                  ) : null
                )}
              </div>
            ) : (
              <div className="text-[12px] text-[#636870] pl-1 py-2">{t.noRecent}</div>
            )}
          </div>

          {/* 3. All ("Todos") with View Switcher: Categoria | Grade | Lista */}
          <div className="flex flex-col gap-2.5 pb-4">
            <div className="relative w-[704px] flex flex-row items-center justify-between pl-1 pr-1">
              <div className="text-[13.5px] font-semibold text-[#1b1b1b]">{t.allTitle}</div>
              <div
                className={
                  viewMenuOpen
                    ? "flex flex-row items-center gap-1.5 text-[12px] text-[#1b1b1b] bg-[#e6e8ec] px-2.5 py-1 rounded-[5px]"
                    : "flex flex-row items-center gap-1.5 text-[12px] text-[#374151] px-2.5 py-1 rounded-[5px]"
                }
                onClick={(e) => {
                  if (e && e.stopPropagation) e.stopPropagation();
                  setViewMenuOpen(!viewMenuOpen);
                }}
              >
                <span>{viewLabel}</span>
                <img src={SVG.chevDown} className="w-[10px] h-[10px]" />
              </div>

              {/* Anchored directly below "Exibição: ... v" button */}
              {viewMenuOpen && (
                <div
                  className="absolute w-[148px] bg-[#ffffff] border border-[#d6dae0] rounded-[8px] p-1 flex flex-col gap-0.5"
                  style={{ top: "28px", right: "0px" }}
                  onClick={(e) => e && e.stopPropagation && e.stopPropagation()}
                >
                  {[
                    { id: "category", label: t.optCategory },
                    { id: "grid", label: t.optGrid },
                    { id: "list", label: t.optList },
                  ].map((opt) => (
                    <div
                      key={opt.id}
                      className={
                        viewMode === opt.id
                          ? "h-[30px] px-3 rounded-[5px] bg-[#eef2f7] flex flex-row items-center gap-2 text-[12px] text-[#1b1b1b] font-medium"
                          : "h-[30px] px-3 rounded-[5px] flex flex-row items-center gap-2 text-[12px] text-[#1b1b1b]"
                      }
                      onClick={() => {
                        setViewMode(opt.id);
                        setViewMenuOpen(false);
                      }}
                    >
                      <span className="w-[10px] text-[12px] text-[#0078d4]">
                        {viewMode === opt.id ? "\u2022" : ""}
                      </span>
                      <span>{opt.label}</span>
                    </div>
                  ))}
                </div>
              )}
            </div>

            {/* Subview 3a: Category Tiles (media_1796559513227_8d05e8f1.png) */}
            {viewMode === "category" && (
              <div className="flex flex-col gap-4">
                {catRows.map((row, ri) => (
                  <div key={ri} className="w-[704px] flex flex-row gap-[16px]">
                    {row.map((cat) => (
                      <CategoryTile
                        key={cat.id}
                        label={cat.label}
                        items={cat.items}
                        onClick={() => setOpenCatId(cat.id)}
                      />
                    ))}
                  </div>
                ))}
              </div>
            )}

            {/* Subview 3b: Alphabetical Grid (media_1796559513229_bc071475.png) */}
            {viewMode === "grid" && (
              <div className="flex flex-col gap-3">
                {alphaGroups.map((grp) => {
                  const rows = [];
                  for (let i = 0; i < grp.items.length; i += 8) {
                    rows.push(grp.items.slice(i, i + 8));
                  }
                  return (
                    <div key={grp.letter} className="flex flex-col gap-1.5">
                      <div className="text-[12.5px] font-semibold text-[#1b1b1b] pl-2 pt-1">
                        {grp.letter}
                      </div>
                      {rows.map((r, ri) => (
                        <div key={ri} className="w-[704px] flex flex-row">
                          {r.map((a, ai) => (
                            <div
                              key={ai}
                              className="w-[88px] h-[82px] rounded-[6px] flex flex-col items-center justify-start pt-1.5 gap-1"
                              onClick={() => runAppEntry(a)}
                            >
                              <WinIcon src={a.icon} size={32} />
                              <TwoLineAppLabel name={a.name} />
                              {a.isSystem && (
                                <div className="text-[10px] text-[#636870]">{t.system}</div>
                              )}
                            </div>
                          ))}
                        </div>
                      ))}
                    </div>
                  );
                })}
              </div>
            )}

            {/* Subview 3c: Alphabetical List (media_1796559513228_93bc87dc.jpg) */}
            {viewMode === "list" && (
              <div className="flex flex-col gap-2">
                {alphaGroups.map((grp) => (
                  <div key={grp.letter} className="flex flex-col gap-0.5">
                    <div className="text-[12.5px] font-semibold text-[#1b1b1b] pl-2 pt-1.5 pb-0.5">
                      {grp.letter}
                    </div>
                    {grp.items.map((a, ai) => (
                      <div
                        key={ai}
                        className="w-[694px] h-[40px] pl-2.5 pr-3 rounded-[6px] flex flex-row items-center gap-3.5"
                        onClick={() => runAppEntry(a)}
                      >
                        <WinIcon src={a.icon} size={24} />
                        <div className="flex flex-col">
                          <div className="text-[12.5px] text-[#1b1b1b]">{a.name}</div>
                          {a.isSystem && (
                            <div className="text-[10.5px] text-[#636870]">{t.system}</div>
                          )}
                        </div>
                      </div>
                    ))}
                  </div>
                ))}
              </div>
            )}
          </div>
        </Ract.ScrollView>
      )}

      {/* Floating Centered Category Modal Overlay (matches media_1796559513231_5572582d.jpg) */}
      {activeCategory && !qLower && !showAllRecent && (
        <div
          className="absolute top-[74px] left-0 w-[784px] h-[562px] flex items-center justify-center"
          style={{ backgroundColor: "rgba(242,243,245,0.58)" }}
          onClick={() => setOpenCatId("")}
        >
          <div
            className="w-[424px] rounded-[12px] bg-[#ffffff] border border-[#d9dde4] pt-6 pb-6 pl-5 pr-5 flex flex-col items-center gap-5"
            onClick={(e) => e && e.stopPropagation && e.stopPropagation()}
          >
            <div className="text-[16px] font-semibold text-[#1b1b1b]">{activeCategory.label}</div>
            <div className="flex flex-col gap-3">
              {[0, 4, 8].map((rowStart) => {
                const slice = activeCategory.items.slice(rowStart, rowStart + 4);
                if (slice.length === 0) return null;
                return (
                  <div key={rowStart} className="w-[384px] flex flex-row">
                    {slice.map((a, idx) => (
                      <div
                        key={idx}
                        className="w-[96px] h-[82px] rounded-[6px] flex flex-col items-center justify-start pt-1.5 gap-1.5"
                        onClick={() => {
                          setOpenCatId("");
                          runAppEntry(a);
                        }}
                      >
                        <WinIcon src={a.icon} size={32} />
                        <TwoLineAppLabel name={a.name} />
                      </div>
                    ))}
                  </div>
                );
              })}
            </div>
          </div>
        </div>
      )}

      {/* Footer */}
      <div className="h-[56px] shrink-0 bg-[#ebedf0] border-t border-[#dfe2e7] pl-11 pr-11 flex flex-row items-center justify-between">
        <div
          className="flex flex-row items-center gap-3"
          onClick={() => openWin("settings")}
        >
          <img src={sys.avatar || SVG.userFallback} className="w-[32px] h-[32px] rounded-full shrink-0" />
          <div className="text-[12.5px] text-[#1b1b1b]">{dispName}</div>
        </div>
        <div className="flex flex-row items-center gap-2">
          {powerOpen && (
            <div className="flex flex-row items-center gap-1.5 mr-1">
              <div
                className="px-2.5 py-1 rounded-[5px] bg-[#ffffff] border border-[#d0d5dd] text-[11.5px] text-[#1b1b1b]"
                onClick={() => launchApp("lock")}
              >
                {t.lock}
              </div>
              <div
                className="px-2.5 py-1 rounded-[5px] bg-[#ffffff] border border-[#d0d5dd] text-[11.5px] text-[#1b1b1b]"
                onClick={() => launchApp("restart")}
              >
                {t.restart}
              </div>
              <div
                className="px-2.5 py-1 rounded-[5px] bg-[#c42b1c] text-[#ffffff] text-[11.5px]"
                onClick={() => launchApp("shutdown")}
              >
                {t.shutdown}
              </div>
            </div>
          )}
          <div
            className="w-[34px] h-[34px] rounded-[6px] flex items-center justify-center"
            onClick={() => setPowerOpen(!powerOpen)}
          >
            <img src={SVG.power} className="w-[18px] h-[18px]" />
          </div>
        </div>
      </div>
    </div>
  );
}
