import { SVG } from "../icons";

export function WinIcon({ src, size = 32, fallback }) {
  if (src) {
    return <img src={src} style={{ width: size + "px", height: size + "px" }} />;
  }
  return (
    fallback || (
      <div
        className="rounded-[6px] bg-[#dde3ec] shrink-0"
        style={{ width: size + "px", height: size + "px" }}
      />
    )
  );
}

export function WindowControls({ onClose }) {
  return (
    <div className="flex flex-row items-start">
      <div className="w-[46px] h-[32px] flex items-center justify-center" onClick={onClose}>
        <img src={SVG.winMin} className="w-[10px] h-[10px]" />
      </div>
      <div className="w-[46px] h-[32px] flex items-center justify-center">
        <img src={SVG.winMax} className="w-[10px] h-[10px]" />
      </div>
      <div className="w-[46px] h-[32px] flex items-center justify-center" onClick={onClose}>
        <img src={SVG.winClose} className="w-[10px] h-[10px]" />
      </div>
    </div>
  );
}

export function WinToggle({ value, onToggle, labelOff, labelOn }) {
  return (
    <div className="flex flex-row items-center gap-2.5" onClick={onToggle}>
      {(labelOff || labelOn) && (
        <span className="text-[12px] text-[#1b1b1b]">{value ? labelOn : labelOff}</span>
      )}
      <div
        className={
          value
            ? "w-[40px] h-[20px] rounded-full bg-[#197278] px-[3px] flex flex-row items-center justify-end"
            : "w-[40px] h-[20px] rounded-full bg-[#f5f6f8] border border-[#757575] px-[3px] flex flex-row items-center justify-start"
        }
      >
        <div
          className={
            value
              ? "w-[12px] h-[12px] rounded-full bg-[#ffffff]"
              : "w-[12px] h-[12px] rounded-full bg-[#5c5c5c]"
          }
        />
      </div>
    </div>
  );
}

export function SettingsCardRow({ icon, title, subtitle, right, onClick }) {
  return (
    <div
      className="w-[652px] h-[64px] shrink-0 bg-[#fbfbfd] border border-[#e5e7eb] rounded-[6px] pl-4 pr-4 flex flex-row items-center justify-between"
      onClick={onClick}
    >
      <div className="flex flex-row items-center gap-4">
        <img src={icon} className="w-[20px] h-[20px] shrink-0" />
        <div className="flex flex-col gap-0.5">
          <div className="text-[13.5px] text-[#1b1b1b]">{title}</div>
          {subtitle && <div className="text-[11.5px] text-[#5c5c5c]">{subtitle}</div>}
        </div>
      </div>
      {right || <img src={SVG.chevRight} className="w-[12px] h-[12px]" />}
    </div>
  );
}

export function TwoLineAppLabel({ name }) {
  const clean = (name || "").trim();
  if (clean.length <= 13) {
    return <div className="text-[11.5px] text-[#1b1b1b] text-center">{clean}</div>;
  }
  const words = clean.split(/\s+/);
  if (words.length >= 2) {
    let l1 = words[0];
    let idx = 1;
    while (idx < words.length - 1 && (l1 + " " + words[idx]).length <= 13) {
      l1 += " " + words[idx];
      idx++;
    }
    let l2 = words.slice(idx).join(" ");
    if (l2.length > 13) l2 = l2.slice(0, 12) + "...";
    return (
      <div className="flex flex-col items-center leading-tight">
        <div className="text-[11.5px] text-[#1b1b1b]">{l1}</div>
        <div className="text-[11.5px] text-[#1b1b1b]">{l2}</div>
      </div>
    );
  }
  return <div className="text-[11.5px] text-[#1b1b1b] text-center">{clean.slice(0, 12) + "..."}</div>;
}
