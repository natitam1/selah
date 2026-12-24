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
    command: "selah key set YOUR_YVP_APP_KEY && selah passage \"PSA.23\" --yvp-id 3034",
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
      // Clipboard may be unavailable in non-secure contexts
    }
  };

  return (
    <div className="mx-auto max-w-2xl overflow-hidden rounded-2xl border border-black/10 bg-[#141622] text-white shadow-xl">
      <div className="flex items-center justify-between border-b border-white/10 px-4 py-2.5">
        <div className="flex items-center gap-1.5">
          {TABS.map((tab) => (
            <button
              key={tab.id}
              type="button"
              onClick={() => {
                setActive(tab.id);
                setCopied(false);
              }}
              className={`rounded-lg px-3 py-1 text-xs font-semibold transition ${
                active === tab.id
                  ? "bg-[#3646FF] text-white"
                  : "text-white/65 hover:text-white"
              }`}
            >
              {tab.label}
            </button>
          ))}
        </div>
        <button
          type="button"
          onClick={handleCopy}
          className="inline-flex items-center gap-1.5 rounded-lg bg-white/10 px-2.5 py-1 text-xs font-medium text-white/90 transition hover:bg-white/20"
        >
          {copied ? (
            <>
              <Check className="h-3.5 w-3.5 text-emerald-400" />
              Copied
            </>
          ) : (
            <>
              <Copy className="h-3.5 w-3.5" />
              Copy
            </>
          )}
        </button>
      </div>
      <div className="flex items-center gap-3 overflow-x-auto px-5 py-4 font-mono text-xs text-white/90 sm:text-sm">
        <Terminal className="h-4 w-4 shrink-0 text-[#7AA2F7]" />
        <code className="whitespace-nowrap">{current.command}</code>
      </div>
    </div>
  );
}
