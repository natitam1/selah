"use client";

import { useState } from "react";
import {
  BookOpen,
  Bookmark,
  Flame,
  Search,
  Sparkles,
  Plus,
  ChevronLeft,
  ChevronRight,
  RotateCw,
  Check,
} from "lucide-react";
import { SelahLogo } from "@/components/SelahLogo";

type ThemeId = "coral" | "rose-pine" | "tokyo-night" | "catppuccin";

interface MockTheme {
  id: ThemeId;
  label: string;
  sidebarBg: string;
  sidebarText: string;
  sidebarMuted: string;
  sidebarPill: string;
  activeTabBg: string;
  activeTabText: string;
  canvasBg: string;
  canvasText: string;
  canvasMuted: string;
  highlightBg: string;
  accent: string;
}

const THEMES: Record<ThemeId, MockTheme> = {
  coral: {
    id: "coral",
    label: "Arc Coral",
    sidebarBg: "#FF8A85",
    sidebarText: "#3A1312",
    sidebarMuted: "rgba(58, 19, 18, 0.65)",
    sidebarPill: "rgba(255, 255, 255, 0.28)",
    activeTabBg: "#FFFFFF",
    activeTabText: "#1E1F29",
    canvasBg: "#FFFFFF",
    canvasText: "#1E1F29",
    canvasMuted: "#6B7280",
    highlightBg: "rgba(255, 214, 10, 0.28)",
    accent: "#3646FF",
  },
  "rose-pine": {
    id: "rose-pine",
    label: "Rosé Pine Dawn",
    sidebarBg: "#EDE7E1",
    sidebarText: "#575279",
    sidebarMuted: "#797593",
    sidebarPill: "rgba(86, 148, 159, 0.14)",
    activeTabBg: "#FAF4ED",
    activeTabText: "#575279",
    canvasBg: "#FAF4ED",
    canvasText: "#575279",
    canvasMuted: "#9893A5",
    highlightBg: "rgba(234, 157, 52, 0.22)",
    accent: "#56949F",
  },
  "tokyo-night": {
    id: "tokyo-night",
    label: "Tokyo Night",
    sidebarBg: "#16161E",
    sidebarText: "#C0CAF5",
    sidebarMuted: "#565F89",
    sidebarPill: "rgba(122, 162, 247, 0.16)",
    activeTabBg: "#24283B",
    activeTabText: "#C0CAF5",
    canvasBg: "#1A1B26",
    canvasText: "#C0CAF5",
    canvasMuted: "#787C99",
    highlightBg: "rgba(224, 175, 104, 0.22)",
    accent: "#7AA2F7",
  },
  catppuccin: {
    id: "catppuccin",
    label: "Catppuccin",
    sidebarBg: "#181825",
    sidebarText: "#CDD6F4",
    sidebarMuted: "#7F849C",
    sidebarPill: "rgba(203, 166, 247, 0.16)",
    activeTabBg: "#313244",
    activeTabText: "#CDD6F4",
    canvasBg: "#1E1E2E",
    canvasText: "#CDD6F4",
    canvasMuted: "#9399B2",
    highlightBg: "rgba(249, 226, 175, 0.2)",
    accent: "#CBA6F7",
  },
};

interface ChapterSample {
  id: string;
  label: string;
  usfm: string;
  subtitle: string;
  verses: { num: number; text: string; highlighted?: boolean }[];
}

const SAMPLES: ChapterSample[] = [
  {
    id: "john-3",
    label: "John 3",
    usfm: "JHN.3",
    subtitle: "Jesus and Nicodemus · Berean Standard Bible (BSB)",
    verses: [
      {
        num: 14,
        text: "Just as Moses lifted up the snake in the wilderness, so the Son of Man must be lifted up,",
      },
      {
        num: 15,
        text: "that everyone who believes in Him may have eternal life.",
      },
      {
        num: 16,
        text: "For God so loved the world that He gave His one and only Son, that everyone who believes in Him shall not perish but have eternal life.",
        highlighted: true,
      },
      {
        num: 17,
        text: "For God did not send His Son into the world to condemn the world, but to save the world through Him.",
      },
    ],
  },
  {
    id: "psalm-23",
    label: "Psalm 23",
    usfm: "PSA.23",
    subtitle: "A Psalm of David · Berean Standard Bible (BSB)",
    verses: [
      {
        num: 1,
        text: "The LORD is my shepherd; I shall not want.",
        highlighted: true,
      },
      {
        num: 2,
        text: "He makes me lie down in green pastures; He leads me beside quiet waters.",
      },
      {
        num: 3,
        text: "He restores my soul; He guides me in the paths of righteousness for the sake of His name.",
      },
      {
        num: 4,
        text: "Even though I walk through the valley of the shadow of death, I will fear no evil, for You are with me.",
      },
    ],
  },
  {
    id: "romans-8",
    label: "Romans 8",
    usfm: "ROM.8",
    subtitle: "More Than Conquerors · Berean Standard Bible (BSB)",
    verses: [
      {
        num: 28,
        text: "And we know that God works all things together for the good of those who love Him, who are called according to His purpose.",
        highlighted: true,
      },
      {
        num: 38,
        text: "For I am convinced that neither death nor life, neither angels nor principalities, neither the present nor the future, nor any powers,",
      },
      {
        num: 39,
        text: "neither height nor depth, nor anything else in all creation, will be able to separate us from the love of God that is in Christ Jesus our Lord.",
      },
    ],
  },
];

export function SelahAppShowcase() {
  const [themeId, setThemeId] = useState<ThemeId>("coral");
  const [sampleId, setSampleId] = useState<string>("john-3");
  const [query, setQuery] = useState<string>("");

  const theme = THEMES[themeId];
  const sample = SAMPLES.find((s) => s.id === sampleId) ?? SAMPLES[0];

  const filteredVerses = query.trim()
    ? sample.verses.filter((v) =>
        v.text.toLowerCase().includes(query.trim().toLowerCase())
      )
    : sample.verses;

  return (
    <div className="mx-auto w-full max-w-[920px] px-2 sm:px-4">
      {/* Floating Framed Desktop Window matching the Arc screenshot geometry */}
      <div
        className="overflow-hidden rounded-[18px] p-[6px] shadow-[0_32px_80px_-18px_rgba(16,22,68,0.48)] ring-1 ring-white/25 transition-colors duration-300"
        style={{ backgroundColor: theme.sidebarBg }}
      >
        <div className="grid min-h-[450px] grid-cols-1 overflow-hidden rounded-[13px] md:grid-cols-[230px_1fr]">
          {/* Left Sidebar (Arc Coral by default, live-switchable to Omarchy themes) */}
          <aside
            className="flex flex-col justify-between p-3.5 transition-colors duration-300"
            style={{
              backgroundColor: theme.sidebarBg,
              color: theme.sidebarText,
            }}
          >
            <div>
              {/* Window controls + chapter nav */}
              <div className="mb-3 flex items-center justify-between">
                <div className="flex items-center gap-1.5">
                  <span className="h-2.5 w-2.5 rounded-full bg-black/20" />
                  <span className="h-2.5 w-2.5 rounded-full bg-black/20" />
                  <span className="h-2.5 w-2.5 rounded-full bg-black/20" />
                </div>
                <div
                  className="flex items-center gap-1.5 opacity-75"
                  style={{ color: theme.sidebarText }}
                >
                  <ChevronLeft className="h-3.5 w-3.5" />
                  <ChevronRight className="h-3.5 w-3.5" />
                  <RotateCw className="h-3 w-3" />
                </div>
              </div>

              {/* Search / Command bar */}
              <div
                className="mb-3 flex items-center gap-2 rounded-lg px-2.5 py-1.5 text-xs"
                style={{ backgroundColor: theme.sidebarPill }}
              >
                <Search className="h-3.5 w-3.5 shrink-0 opacity-75" />
                <input
                  type="text"
                  value={query}
                  onChange={(e) => setQuery(e.target.value)}
                  placeholder="Search or jump (/)…"
                  aria-label="Filter preview verses"
                  className="w-full bg-transparent text-xs outline-none placeholder:opacity-65"
                  style={{ color: theme.sidebarText }}
                />
              </div>

              {/* 3 Quick Action Tiles (mirroring the Arc sidebar icon tiles) */}
              <div className="mb-4 grid grid-cols-3 gap-1.5">
                {[
                  { icon: Flame, label: "VOTD" },
                  { icon: Bookmark, label: "Saved" },
                  { icon: Sparkles, label: "Zen" },
                ].map(({ icon: Icon, label }) => (
                  <div
                    key={label}
                    className="flex flex-col items-center justify-center gap-1 rounded-lg py-2 text-[10px] font-medium"
                    style={{ backgroundColor: theme.sidebarPill }}
                  >
                    <Icon className="h-3.5 w-3.5" />
                    <span>{label}</span>
                  </div>
                ))}
              </div>

              {/* Pinned Books Section */}
              <div className="mb-1.5 px-1 text-[10px] font-semibold uppercase tracking-wider opacity-65">
                Reading
              </div>
              <div className="space-y-1">
                {SAMPLES.map((item) => {
                  const active = item.id === sample.id;
                  return (
                    <button
                      key={item.id}
                      type="button"
                      onClick={() => {
                        setSampleId(item.id);
                        setQuery("");
                      }}
                      className="flex w-full items-center justify-between rounded-lg px-2.5 py-2 text-left text-xs font-medium transition-all"
                      style={{
                        backgroundColor: active ? theme.activeTabBg : "transparent",
                        color: active ? theme.activeTabText : theme.sidebarText,
                      }}
                    >
                      <span className="flex items-center gap-2">
                        <BookOpen className="h-3.5 w-3.5 opacity-80" />
                        {item.label}
                      </span>
                      <span className="font-mono text-[10px] opacity-60">
                        {item.usfm}
                      </span>
                    </button>
                  );
                })}
              </div>

              <div
                className="mt-3 flex items-center gap-2 border-t border-black/10 pt-3 text-xs opacity-75"
                style={{ color: theme.sidebarText }}
              >
                <Plus className="h-3.5 w-3.5" />
                <span>YouVersion · BSB Offline</span>
              </div>
            </div>

            {/* Live Omarchy Theme Switcher inside the mockup */}
            <div className="mt-4 pt-3">
              <div className="mb-1.5 text-[10px] font-semibold uppercase tracking-wider opacity-65">
                Live Omarchy Theme
              </div>
              <div className="flex flex-wrap gap-1.5">
                {(Object.keys(THEMES) as ThemeId[]).map((id) => {
                  const t = THEMES[id];
                  const selected = id === themeId;
                  return (
                    <button
                      key={id}
                      type="button"
                      onClick={() => setThemeId(id)}
                      className="flex items-center gap-1 rounded-full px-2 py-0.5 text-[10px] font-semibold transition"
                      style={{
                        backgroundColor: selected
                          ? theme.activeTabBg
                          : theme.sidebarPill,
                        color: selected ? theme.activeTabText : theme.sidebarText,
                      }}
                    >
                      {selected && <Check className="h-2.5 w-2.5" />}
                      {t.label}
                    </button>
                  );
                })}
              </div>
            </div>
          </aside>

          {/* Right Scripture Reading Canvas */}
          <main
            className="flex flex-col justify-between p-6 sm:p-9 transition-colors duration-300"
            style={{
              backgroundColor: theme.canvasBg,
              color: theme.canvasText,
            }}
          >
            <div>
              {/* Quiet Top Header inside reading pane */}
              <div className="mb-6 flex items-center justify-between border-b border-black/8 pb-3">
                <span
                  className="inline-flex items-center gap-2 text-xs font-bold uppercase tracking-[0.22em]"
                  style={{ color: theme.accent }}
                >
                  <SelahLogo className="h-4 w-4 shrink-0" />
                  <span>SELAH · {sample.usfm}</span>
                </span>
                <div
                  className="flex items-center gap-4 text-[11px] font-medium"
                  style={{ color: theme.canvasMuted }}
                >
                  <span>BSB</span>
                  <span>18px Literata</span>
                  <span className="rounded border border-current/25 px-1.5 py-0.5 font-mono text-[10px]">
                    ?
                  </span>
                </div>
              </div>

              {/* Editorial Chapter Title */}
              <div className="mb-5">
                <h3 className="font-serif-scripture text-2xl font-bold tracking-tight sm:text-3xl">
                  {sample.label}
                </h3>
                <p
                  className="mt-1 text-xs"
                  style={{ color: theme.canvasMuted }}
                >
                  {sample.subtitle}
                </p>
              </div>

              {/* Scripture Verses */}
              <div className="space-y-3.5 font-serif-scripture text-[16px] leading-[1.78] sm:text-[17.5px]">
                {filteredVerses.length === 0 ? (
                  <p className="text-sm italic opacity-70">
                    No matching verses in this preview chapter.
                  </p>
                ) : (
                  filteredVerses.map((v) => (
                    <p
                      key={v.num}
                      className="rounded-md px-2.5 py-1.5 transition-colors"
                      style={{
                        backgroundColor: v.highlighted
                          ? theme.highlightBg
                          : "transparent",
                      }}
                    >
                      <sup
                        className="mr-2 font-sans text-[11px] font-semibold"
                        style={{ color: theme.canvasMuted }}
                      >
                        {v.num}
                      </sup>
                      {v.text}
                    </p>
                  ))
                )}
              </div>
            </div>

            {/* Required Public-Domain / YouVersion Attribution Footer */}
            <div
              className="mt-6 flex flex-wrap items-center justify-between gap-2 border-t border-black/8 pt-3 text-[11px]"
              style={{ color: theme.canvasMuted }}
            >
              <span>Public Domain (CC0) · Berean Standard Bible</span>
              <span className="font-mono text-[10px]">
                FTS5 Search: 0.4ms · GTK4 Wayland
              </span>
            </div>
          </main>
        </div>
      </div>
    </div>
  );
}
