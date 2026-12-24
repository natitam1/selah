"use client";

import { useState } from "react";
import { Check, Copy, Terminal } from "lucide-react";

const TABS = [
  {
    id: "source",
    label: "Build on Omarchy",
    command:
      "git clone https://github.com/natnael-eyuel-dev/selah && cd selah && ./scripts/install-local.sh",
  },
  {
    id: "cli",
    label: "Headless CLI",
    command: 'selah passage "John 3:16" --json && selah search "shepherd" --limit 5',
  },
  {
    id: "yvp",
    label: "Connect YouVersion",
    command: 'selah key set YOUR_YVP_APP_KEY && selah passage "PSA.23" --yvp-id 3034',
  },
];

export function InstallTabs() {
  const [active, setActive] = useState(TABS[0].id);
  const [copied, setCopied] = useState(false);

  const current = TABS.find((t) => t.id === active) ?? TABS[0];

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(current.command);
      setCopied(true);
      setTimeout(() => setCopied(false), 1800);
    } catch {
      // Clipboard may be unavailable in restricted contexts
    }
  };

  return (
    <div className="mx-auto w-full max-w-3xl overflow-hidden rounded-2xl border border-black/10 bg-[#121520] text-white shadow-[0_20px_50px_-20px_rgba(17,19,27,0.35)]">
      <div className="flex flex-wrap items-center justify-between gap-2 border-b border-white/10 px-4 py-3">
        <div className="flex flex-wrap items-center gap-1.5">
          {TABS.map((tab) => (
            <button
              key={tab.id}
              type="button"
              onClick={() => {
                setActive(tab.id);
                setCopied(false);
              }}
              className={`rounded-full px-3.5 py-1.5 text-xs font-medium transition-colors duration-150 ${
                active === tab.id
                  ? "bg-[#3142FF] text-white"
                  : "text-white/70 hover:bg-white/10 hover:text-white"
              }`}
            >
              {tab.label}
            </button>
          ))}
        </div>
        <button
          type="button"
          onClick={handleCopy}
          className="inline-flex items-center gap-1.5 rounded-full bg-white/10 px-3.5 py-1.5 text-xs font-medium text-white transition-colors duration-150 hover:bg-white/20"
        >
          {copied ? (
            <>
              <Check className="h-3.5 w-3.5 text-emerald-400" strokeWidth={2} />
              Copied
            </>
          ) : (
            <>
              <Copy className="h-3.5 w-3.5" strokeWidth={1.75} />
              Copy
            </>
          )}
        </button>
      </div>
      <div className="flex items-start gap-3 px-5 py-4 text-left font-mono text-[12px] leading-relaxed text-white/90 sm:text-[13px]">
        <Terminal className="mt-0.5 h-4 w-4 shrink-0 text-[#8FA2FF]" strokeWidth={1.75} />
        <code className="break-words">{current.command}</code>
      </div>
    </div>
  );
}
