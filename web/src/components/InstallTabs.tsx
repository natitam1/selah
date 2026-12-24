"use client";

import { useState } from "react";
import { Check, Copy } from "lucide-react";

interface InstallTab {
  id: string;
  label: string;
  lines: string[];
  copyText: string;
  note: string;
  noteHref?: string;
  noteLinkText?: string;
}

const TABS: InstallTab[] = [
  {
    id: "source",
    label: "Build on Omarchy",
    lines: [
      "git clone https://github.com/natnael-eyuel-dev/selah",
      "cd selah",
      "./scripts/install-local.sh",
    ],
    copyText:
      "git clone https://github.com/natnael-eyuel-dev/selah && cd selah && ./scripts/install-local.sh",
    note: "Builds the native Rust + GTK4 release binary and installs desktop assets",
  },
  {
    id: "cli",
    label: "Headless CLI",
    lines: [
      'selah passage "John 3:16" --json',
      'selah search "shepherd" --limit 5',
    ],
    copyText: 'selah passage "John 3:16" --json && selah search "shepherd" --limit 5',
    note: "Queries the bundled BSB index offline with no display required",
  },
  {
    id: "yvp",
    label: "Connect YouVersion",
    lines: [
      "selah key set YOUR_YVP_APP_KEY",
      'selah passage "PSA.23" --yvp-id 3034',
    ],
    copyText: 'selah key set YOUR_YVP_APP_KEY && selah passage "PSA.23" --yvp-id 3034',
    note: "Stored in Linux Secret Service (oo7). Get a free App Key at ",
    noteHref: "https://platform.youversion.com",
    noteLinkText: "platform.youversion.com",
  },
];

export function InstallTabs() {
  const [active, setActive] = useState(TABS[0].id);
  const [copied, setCopied] = useState(false);

  const current = TABS.find((t) => t.id === active) ?? TABS[0];

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(current.copyText);
      setCopied(true);
      setTimeout(() => setCopied(false), 1800);
    } catch {
      // Clipboard may be unavailable in restricted contexts
    }
  };

  return (
    <div className="mx-auto w-full max-w-[680px] overflow-hidden rounded-[20px] border border-black/10 bg-[#11131b] text-left text-white shadow-[0_24px_60px_-24px_rgba(17,19,27,0.38)]">
      {/* Header bar: pill tabs + copy action */}
      <div className="flex flex-wrap items-center justify-between gap-3 border-b border-white/10 px-4 py-3 sm:px-5">
        <div
          role="tablist"
          aria-label="Install and usage commands"
          className="flex flex-wrap items-center gap-1"
        >
          {TABS.map((tab) => {
            const isActive = active === tab.id;
            return (
              <button
                key={tab.id}
                role="tab"
                type="button"
                aria-selected={isActive}
                onClick={() => {
                  setActive(tab.id);
                  setCopied(false);
                }}
                className={`rounded-full px-3.5 py-1.5 text-xs font-medium transition-colors duration-150 ${
                  isActive
                    ? "bg-white text-[#11131b]"
                    : "text-white/65 hover:bg-white/10 hover:text-white"
                }`}
              >
                {tab.label}
              </button>
            );
          })}
        </div>

        <button
          type="button"
          onClick={handleCopy}
          aria-label={copied ? "Command copied" : "Copy command"}
          className="inline-flex items-center gap-1.5 rounded-full bg-white/10 px-3.5 py-1.5 text-xs font-medium text-white/90 transition-colors duration-150 hover:bg-white/18 hover:text-white"
        >
          {copied ? (
            <>
              <Check className="h-3.5 w-3.5 text-emerald-400" strokeWidth={2} />
              <span>Copied</span>
            </>
          ) : (
            <>
              <Copy className="h-3.5 w-3.5 text-white/70" strokeWidth={1.75} />
              <span>Copy</span>
            </>
          )}
        </button>
      </div>

      {/* Multi-line command body: zero awkward mid-word wrapping */}
      <div className="px-5 py-5 font-mono text-[13px] leading-[1.9] text-white/92 sm:px-6 sm:text-[13.5px]">
        <div className="space-y-0.5 overflow-x-auto">
          {current.lines.map((line) => (
            <div key={line} className="flex items-start gap-3 whitespace-nowrap">
              <span
                aria-hidden="true"
                className="select-none text-white/35"
              >
                $
              </span>
              <code className="text-white/92">{line}</code>
            </div>
          ))}
        </div>
      </div>

      {/* Quiet contextual footnote */}
      <div className="border-t border-white/8 bg-white/[0.02] px-5 py-3 text-xs text-white/55 sm:px-6">
        {current.note}
        {current.noteHref && current.noteLinkText && (
          <a
            href={current.noteHref}
            target="_blank"
            rel="noreferrer"
            className="text-white/85 underline underline-offset-2 transition-colors hover:text-white"
          >
            {current.noteLinkText}
          </a>
        )}
      </div>
    </div>
  );
}
