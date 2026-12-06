function svgUri(xml) {
  return "data:image/svg+xml;utf8," + encodeURIComponent(xml);
}

export const SVG = {
  // Exact official Windows 11 Start button vector from MicrosoftWindows.Client.Core\Icons\WindowsLogo.svg
  winStart: svgUri(
    '<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 12 12" fill="none">' +
      '<defs><linearGradient id="w11g" x1="1.74259" y1="0" x2="9.23502" y2="11.5" gradientUnits="userSpaceOnUse">' +
      '<stop stop-color="#4DD2FF"/><stop offset="0.75" stop-color="#0078D4"/></linearGradient></defs>' +
      '<path d="M5.5 11.5H0.5C0.223858 11.5 0 11.2761 0 11V6H5.5V11.5ZM11.5 11C11.5 11.2761 11.2761 11.5 11 11.5H6V6H11.5V11ZM5.5 5.5H0V0.5C0 0.223858 0.223858 0 0.5 0H5.5V5.5ZM11 0C11.2761 0 11.5 0.223858 11.5 0.5V5.5H6V0H11Z" fill="url(#w11g)"/>' +
    "</svg>"
  ),
  searchDark: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="#1b1b1b" stroke-width="1.65" stroke-linecap="round"><circle cx="8.5" cy="8.5" r="5.6"/><line x1="13" y1="13" x2="17.2" y2="17.2"/></svg>'),
  searchBlue: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="#157299" stroke-width="1.75" stroke-linecap="round"><circle cx="8.5" cy="8.5" r="5.6"/><line x1="13" y1="13" x2="17.2" y2="17.2"/></svg>'),
  searchGray: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="#5c5c5c" stroke-width="1.5" stroke-linecap="round"><circle cx="8.5" cy="8.5" r="5.4"/><line x1="12.8" y1="12.8" x2="17" y2="17"/></svg>'),
  taskView: svgUri(
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">' +
      '<rect x="2.5" y="6.5" width="13" height="13" rx="1.8" fill="#2b2b2b"/>' +
      '<rect x="8.5" y="3.5" width="13" height="13" rx="1.8" fill="#f8fafc" fill-opacity="0.92" stroke="#cbd5e1" stroke-width="1"/>' +
    "</svg>"
  ),
  // Exact 10x10 1px-stroke Windows 11 Caption Controls
  winMin: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><line x1="0" y1="5" x2="10" y2="5" stroke="#1b1b1b" stroke-width="1"/></svg>'),
  winMax: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><rect x="0.5" y="0.5" width="9" height="9" rx="1" fill="none" stroke="#1b1b1b" stroke-width="1"/></svg>'),
  winClose: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><path d="M0.5 0.5L9.5 9.5M9.5 0.5L0.5 9.5" stroke="#1b1b1b" stroke-width="1"/></svg>'),
  backArrow: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="#1b1b1b" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"><line x1="13" y1="8" x2="3" y2="8"/><polyline points="7 4 3 8 7 12"/></svg>'),
  fwdArrow: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="#9ca3af" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"><line x1="3" y1="8" x2="13" y2="8"/><polyline points="9 4 13 8 9 12"/></svg>'),
  upArrow: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="#1b1b1b" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"><line x1="8" y1="13" x2="8" y2="3"/><polyline points="4 7 8 3 12 7"/></svg>'),
  refresh: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="#1b1b1b" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"><path d="M13 8a5 5 0 1 1-1.3-3.4"/><polyline points="13 2.5 13 5.5 10 5.5"/></svg>'),
  chevLeft: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12" fill="none" stroke="#5c5c5c" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"><polyline points="8 2 4 6 8 10"/></svg>'),
  chevRight: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12" fill="none" stroke="#5c5c5c" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"><polyline points="4 2 8 6 4 10"/></svg>'),
  chevDown: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12" fill="none" stroke="#5c5c5c" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"><polyline points="2 4 6 8 10 4"/></svg>'),
  power: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="#1b1b1b" stroke-width="1.4" stroke-linecap="round"><path d="M14.8 5.4a6.8 6.8 0 1 1-9.6 0"/><line x1="10" y1="2.2" x2="10" y2="10"/></svg>'),
  trayNet: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="#1b1b1b" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"><rect x="2.5" y="3.5" width="15" height="10" rx="1.5"/><line x1="6.5" y1="16.5" x2="13.5" y2="16.5"/><line x1="10" y1="13.5" x2="10" y2="16.5"/></svg>'),
  trayVol: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="#1b1b1b" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"><polygon points="9.5 4 5.5 7.5 2.5 7.5 2.5 12.5 5.5 12.5 9.5 16 9.5 4"/><path d="M13 7.2a4 4 0 0 1 0 5.6"/><path d="M15.8 4.8a7.5 7.5 0 0 1 0 10.4"/></svg>'),
  userFallback: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 40"><circle cx="20" cy="20" r="20" fill="#cbd5e1"/><circle cx="20" cy="15" r="6.5" fill="#64748b"/><path d="M8 35c2.2-6.5 7-10 12-10s9.8 3.5 12 10" fill="#64748b"/></svg>'),
  bloomThumb: svgUri(
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 112 56">' +
      '<defs><linearGradient id="bg" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="#cfe4ff"/><stop offset="100%" stop-color="#9ec5fe"/></linearGradient></defs>' +
      '<rect width="112" height="56" fill="url(#bg)"/>' +
      '<circle cx="56" cy="34" r="24" fill="#1d4ed8"/>' +
      '<circle cx="46" cy="26" r="18" fill="#2563eb"/>' +
      '<circle cx="66" cy="26" r="18" fill="#3b82f6"/>' +
      '<circle cx="56" cy="18" r="13" fill="#60a5fa"/>' +
    "</svg>"
  ),

  // Exact Windows 11 File Explorer Command Bar Icons
  expNew: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18" fill="none" stroke="#1b1b1b" stroke-width="1.2"><circle cx="9" cy="9" r="7"/><line x1="9" y1="5.5" x2="9" y2="12.5"/><line x1="5.5" y1="9" x2="12.5" y2="9"/></svg>'),
  expCut: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18" fill="none" stroke="#374151" stroke-width="1.2" stroke-linecap="round"><circle cx="5.5" cy="13.5" r="2"/><circle cx="12.5" cy="13.5" r="2"/><line x1="6.7" y1="11.8" x2="12.5" y2="3.5"/><line x1="11.3" y1="11.8" x2="5.5" y2="3.5"/></svg>'),
  expCopy: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18" fill="none" stroke="#0078d4" stroke-width="1.2"><rect x="6" y="5.5" width="8.5" height="9.5" rx="1.4" stroke="#1b1b1b"/><path d="M4.5 12H4a1.2 1.2 0 0 1-1.2-1.2V4.2A1.2 1.2 0 0 1 4 3h5.5A1.2 1.2 0 0 1 10.7 4.2v.6" stroke="#0078d4"/></svg>'),
  expPaste: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18" fill="none" stroke="#64748b" stroke-width="1.2"><rect x="4" y="4" width="10" height="11.5" rx="1.4"/><rect x="6.5" y="2.2" width="5" height="2.6" rx="0.8" fill="#ffffff" stroke="#0078d4"/></svg>'),
  expRename: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18" fill="none" stroke="#1b1b1b" stroke-width="1.2"><rect x="2.5" y="5" width="13" height="8" rx="1.2"/><path d="M6.2 11.2L7.7 6.8l1.5 4.4M6.6 10h2.2" stroke-linecap="round"/><line x1="11.8" y1="3" x2="11.8" y2="15" stroke="#0078d4" stroke-width="1.3"/></svg>'),
  expShare: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18" fill="none" stroke="#64748b" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round"><path d="M10.5 4.5L14.5 8.5l-4 4"/><path d="M14 8.5H8.5a4.5 4.5 0 0 0-4.5 4.5v1"/></svg>'),
  expDel: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18" fill="none" stroke="#64748b" stroke-width="1.2" stroke-linecap="round"><line x1="3.5" y1="5" x2="14.5" y2="5"/><path d="M7 5V3.5h4V5"/><path d="M5 5l.8 10h6.4l.8-10"/></svg>'),
  expSort: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18" fill="none" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"><path d="M6 14V4M3.5 6.5L6 4l2.5 2.5" stroke="#1b1b1b"/><path d="M12 4v10M9.5 11.5L12 14l2.5-2.5" stroke="#0078d4"/></svg>'),
  expView: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18" fill="none" stroke="#1b1b1b" stroke-width="1.2"><rect x="2.5" y="4" width="4" height="4" rx="0.8"/><line x1="8.5" y1="6" x2="15.5" y2="6"/><rect x="2.5" y="10" width="4" height="4" rx="0.8"/><line x1="8.5" y1="12" x2="15.5" y2="12"/></svg>'),
  expDetails: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18" fill="none" stroke="#1b1b1b" stroke-width="1.2"><rect x="2.5" y="3.5" width="13" height="11" rx="1.5"/><line x1="10.5" y1="3.5" x2="10.5" y2="14.5" stroke="#0078d4"/><line x1="12" y1="6.5" x2="14" y2="6.5" stroke="#0078d4"/><line x1="12" y1="9" x2="14" y2="9" stroke="#0078d4"/><line x1="12" y1="11.5" x2="14" y2="11.5" stroke="#0078d4"/></svg>'),
  expPin: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14" fill="#9ca3af"><path d="M8.8 1.5l3.7 3.7-.9.9-1.1-.4-2.3 2.3.5 1.8-.8.8-2.3-2.3-2.9 2.9-.7-.7 2.9-2.9-2.3-2.3.8-.8 1.8.5 2.3-2.3-.4-1.1.7-.1z"/></svg>'),
  expGallery: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20"><rect x="2" y="3.5" width="16" height="13" rx="2" fill="#0284c7"/><circle cx="7" cy="7.5" r="1.7" fill="#bae6fd"/><path d="M3 15l4.2-4.5 3.1 3 2.5-2.2L17 15H3z" fill="#e0f2fe"/></svg>'),

  // Exact Explorer "Visualizar" Dropdown Menu Icons (media_1796559513239_7ad56dfc.png)
  viewXL: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18" fill="none" stroke="#475569" stroke-width="1.2"><rect x="2.5" y="2.5" width="13" height="10" rx="1.3"/><line x1="5" y1="15" x2="13" y2="15"/></svg>'),
  viewLg: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18" fill="none" stroke="#475569" stroke-width="1.2"><rect x="3.5" y="3.5" width="11" height="8" rx="1.2"/><line x1="5" y1="14" x2="13" y2="14"/></svg>'),
  viewMd: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18" fill="none" stroke="#475569" stroke-width="1.2"><rect x="5" y="3.5" width="8" height="6" rx="1"/><line x1="5" y1="12" x2="13" y2="12"/><line x1="6" y1="14.5" x2="12" y2="14.5"/></svg>'),
  viewSm: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18" fill="none" stroke="#475569" stroke-width="1.2"><rect x="3" y="3" width="4.8" height="4.8" rx="1"/><rect x="10.2" y="3" width="4.8" height="4.8" rx="1"/><rect x="3" y="10.2" width="4.8" height="4.8" rx="1"/><rect x="10.2" y="10.2" width="4.8" height="4.8" rx="1"/></svg>'),
  viewList: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18" fill="none" stroke="#475569" stroke-width="1.2" stroke-linecap="round"><line x1="3" y1="4.5" x2="7.5" y2="4.5"/><line x1="10.5" y1="4.5" x2="15" y2="4.5"/><line x1="3" y1="9" x2="7.5" y2="9"/><line x1="10.5" y1="9" x2="15" y2="9"/><line x1="3" y1="13.5" x2="7.5" y2="13.5"/><line x1="10.5" y1="13.5" x2="15" y2="13.5"/></svg>'),
  viewDet: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18" fill="none" stroke="#475569" stroke-width="1.2" stroke-linecap="round"><line x1="2.5" y1="4.5" x2="15.5" y2="4.5"/><line x1="2.5" y1="7.5" x2="15.5" y2="7.5"/><line x1="2.5" y1="10.5" x2="15.5" y2="10.5"/><line x1="2.5" y1="13.5" x2="15.5" y2="13.5"/></svg>'),
  viewTiles: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18" fill="none" stroke="#475569" stroke-width="1.2" stroke-linecap="round"><rect x="2.5" y="3.5" width="4" height="4" rx="1"/><line x1="8.5" y1="5.5" x2="15.5" y2="5.5"/><rect x="2.5" y="10.5" width="4" height="4" rx="1"/><line x1="8.5" y1="12.5" x2="15.5" y2="12.5"/></svg>'),
  viewContent: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18" fill="none" stroke="#475569" stroke-width="1.2" stroke-linecap="round"><circle cx="4.5" cy="5" r="1.4"/><line x1="8" y1="5" x2="15" y2="5"/><circle cx="4.5" cy="9.5" r="1.4"/><line x1="8" y1="9.5" x2="15" y2="9.5"/><circle cx="4.5" cy="14" r="1.4"/><line x1="8" y1="14" x2="15" y2="14"/></svg>'),
  panePreview: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18" fill="none" stroke="#475569" stroke-width="1.2"><rect x="2.5" y="3.5" width="13" height="11" rx="1.5"/><line x1="10.5" y1="3.5" x2="10.5" y2="14.5" stroke="#0078d4"/></svg>'),
  icProperties: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18" fill="none" stroke="#475569" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round"><path d="M12.8 4.2a3.2 3.2 0 0 0-4.1 4.1l-4.5 4.5a1.2 1.2 0 1 0 1.7 1.7l4.5-4.5a3.2 3.2 0 0 0 4.1-4.1l-1.8 1.8-1.7-1.7 1.8-1.8z"/></svg>'),
  icInfoCircle: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 18"><circle cx="9" cy="9" r="7.5" fill="#475569"/><rect x="8.3" y="8" width="1.4" height="5" rx="0.7" fill="#ffffff"/><circle cx="9" cy="5.5" r="0.9" fill="#ffffff"/></svg>'),

  // Colorful Windows 11 Settings Sidebar Icons (20x20)
  navHome: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20"><path d="M10 2.5L2.5 9h2v8h11V9h2L10 2.5z" fill="#e09f67" stroke="#b96d34" stroke-width="0.8"/><rect x="8" y="11" width="4" height="6" rx="0.6" fill="#2563eb"/></svg>'),
  navSystem: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20"><rect x="2" y="3.5" width="16" height="10.5" rx="1.5" fill="#0ea5e9" stroke="#0369a1" stroke-width="0.8"/><rect x="6.5" y="15.5" width="7" height="1.5" rx="0.7" fill="#64748b"/></svg>'),
  navBt: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20"><rect x="4.5" y="2" width="11" height="16" rx="5.5" fill="#0284c7"/><path d="M7.5 7l5 5-2.5 2.5v-9L12.5 8l-5 5" fill="none" stroke="#ffffff" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"/></svg>'),
  navNet: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20"><path d="M2.5 7.5a11 11 0 0 1 15 0L10 16.5 2.5 7.5z" fill="#0ea5e9"/><circle cx="10" cy="15" r="1.8" fill="#0369a1"/></svg>'),
  navPers: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20"><path d="M14.5 3.5l2 2-7.5 7.5-2.5.5.5-2.5 7.5-7.5z" fill="#64748b"/><path d="M4.5 14c1.2 0 2.5.8 2.5 2 0 1.4-1.5 2-3.5 1.8.6-.8.2-3.8 1-3.8z" fill="#f97316"/></svg>'),
  navApps: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20"><rect x="3" y="3" width="6" height="6" rx="1.2" fill="#64748b"/><rect x="11" y="3" width="6" height="6" rx="1.2" fill="#0ea5e9"/><rect x="3" y="11" width="6" height="6" rx="1.2" fill="#475569"/><rect x="11" y="11" width="6" height="6" rx="1.2" fill="#94a3b8"/></svg>'),
  navAcc: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20"><circle cx="10" cy="6.5" r="3.5" fill="#14b8a6"/><path d="M4 16.8c1.2-3.6 3.5-5.3 6-5.3s4.8 1.7 6 5.3H4z" fill="#0d9488"/></svg>'),
  navTime: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20"><circle cx="10" cy="10" r="7.5" fill="#38bdf8"/><circle cx="13" cy="13" r="4.5" fill="#f8fafc" stroke="#0284c7" stroke-width="1"/><polyline points="13 10.8 13 13 14.5 13.8" fill="none" stroke="#0284c7" stroke-width="1"/></svg>'),
  navGame: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20"><rect x="2.5" y="6" width="15" height="8.5" rx="4" fill="#94a3b8"/><line x1="6.5" y1="8.5" x2="6.5" y2="12" stroke="#1e293b" stroke-width="1.3"/><line x1="4.8" y1="10.2" x2="8.2" y2="10.2" stroke="#1e293b" stroke-width="1.3"/><circle cx="13.5" cy="9.2" r="1" fill="#2563eb"/><circle cx="15" cy="11" r="1" fill="#0ea5e9"/></svg>'),
  navAccs: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20"><circle cx="10" cy="4.2" r="2" fill="#0284c7"/><path d="M4 7.5h12M10 7.5v5m0 0l-2.5 5m2.5-5l2.5 5" stroke="#0284c7" stroke-width="1.8" stroke-linecap="round"/></svg>'),
  navPriv: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20"><path d="M10 2.5l6.5 2.5v4.8c0 4.2-2.8 6.8-6.5 8.2-3.7-1.4-6.5-4-6.5-8.2V5L10 2.5z" fill="#94a3b8" stroke="#64748b" stroke-width="0.8"/></svg>'),
  navUpd: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20"><circle cx="10" cy="10" r="7.8" fill="#0284c7"/><path d="M6.8 9.5a3.5 3.5 0 0 1 6-1.8M13.2 10.5a3.5 3.5 0 0 1-6 1.8" fill="none" stroke="#ffffff" stroke-width="1.4" stroke-linecap="round"/></svg>'),

  // Thin 1.3px Monochrome Fluent Row Icons for Settings Cards
  icDisplay: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="#1b1b1b" stroke-width="1.3"><rect x="2.5" y="4" width="15" height="10" rx="1.3"/><line x1="6" y1="16.5" x2="14" y2="16.5"/></svg>'),
  icSound: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="#1b1b1b" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"><polygon points="9.5 4.5 5.5 7.8 2.5 7.8 2.5 12.2 5.5 12.2 9.5 15.5 9.5 4.5"/><path d="M13 7.5a3.8 3.8 0 0 1 0 5"/><path d="M15.6 5.2a7 7 0 0 1 0 9.6"/></svg>'),
  icBell: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="#1b1b1b" stroke-width="1.3"><path d="M10 3.2a4.5 4.5 0 0 0-4.5 4.5v3.5l-1.5 2h12l-1.5-2V7.7A4.5 4.5 0 0 0 10 3.2z"/><path d="M8.5 15.5a1.6 1.6 0 0 0 3 0"/></svg>'),
  icFocus: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="#1b1b1b" stroke-width="1.3"><circle cx="10" cy="10" r="6.5" stroke-dasharray="2 2"/><path d="M10 5.5a4.5 4.5 0 0 1 0 9z" fill="#1b1b1b"/></svg>'),
  icPower: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="#1b1b1b" stroke-width="1.3" stroke-linecap="round"><path d="M14.5 5.8a6.3 6.3 0 1 1-9 0"/><line x1="10" y1="2.8" x2="10" y2="10"/></svg>'),
  icStorage: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="#1b1b1b" stroke-width="1.3"><rect x="2.5" y="7" width="15" height="6" rx="1.5"/><circle cx="14.5" cy="10" r="0.9" fill="#1b1b1b"/></svg>'),
  icShare: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="#1b1b1b" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"><path d="M11 5l4.5 4.5L11 14"/><path d="M15 9.5H8.5a4.5 4.5 0 0 0-4.5 4.5v1.5"/></svg>'),
  icMulti: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="#1b1b1b" stroke-width="1.3"><rect x="2.5" y="5.5" width="9" height="9" rx="1.2"/><rect x="8.5" y="3.5" width="9" height="9" rx="1.2" fill="#fbfbfd"/></svg>'),
  icAdv: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="#1b1b1b" stroke-width="1.3" stroke-linecap="round"><line x1="4" y1="6" x2="16" y2="6"/><circle cx="8" cy="6" r="1.8" fill="#fbfbfd"/><line x1="4" y1="14" x2="16" y2="14"/><circle cx="13" cy="14" r="1.8" fill="#fbfbfd"/></svg>'),
  icLang: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="#1b1b1b" stroke-width="1.3"><circle cx="8.5" cy="8.5" r="5.5"/><ellipse cx="8.5" cy="8.5" rx="2.4" ry="5.5"/><line x1="3" y1="8.5" x2="14" y2="8.5"/><path d="M12.5 16.5l2.2-5.5 2.2 5.5M13.2 15h3"/></svg>'),
  icLock: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="#1b1b1b" stroke-width="1.3"><rect x="2.5" y="4" width="13" height="9.5" rx="1.3"/><rect x="12.5" y="11.5" width="5" height="4.5" rx="0.8" fill="#fbfbfd"/><path d="M13.5 11.5v-1.2a1.5 1.5 0 0 1 3 0v1.2"/></svg>'),
  icEthHero: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 72 64" fill="none" stroke="#0078d4" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"><rect x="6" y="10" width="44" height="34" rx="4"/><line x1="18" y1="54" x2="38" y2="54"/><line x1="28" y1="44" x2="28" y2="54"/><rect x="52" y="8" width="14" height="18" rx="2"/><line x1="59" y1="26" x2="59" y2="54"/></svg>'),
  icSyncHero: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 56 56" fill="none" stroke="#0078d4" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"><path d="M12 25A17 17 0 0 1 42 16"/><polyline points="43 8 43 17 34 17"/><path d="M44 31A17 17 0 0 1 14 40"/><polyline points="13 48 13 39 22 39"/></svg>'),
  icBlueNet: svgUri('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 22 22" fill="none" stroke="#0078d4" stroke-width="1.5"><rect x="3" y="4" width="13" height="10" rx="1.5"/><line x1="6" y1="17" x2="13" y2="17"/><rect x="16.5" y="3.5" width="3.5" height="5.5" rx="0.8"/><line x1="18.2" y1="9" x2="18.2" y2="17"/></svg>'),
};
