"use client";

import { useState } from "react";
import {
  BookOpen,
  Bookmark,
  Flame,
  Search,
  Plus,
  ChevronLeft,
  ChevronRight,
  RotateCw,
  Check,
  Maximize2,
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
  dotColor: string;
  activeTabBg: string;
  activeTabText: string;
  canvasBg: string;
  canvasText: string;
  canvasMuted: string;
  borderSubtle: string;
  highlightBg: string;
  accent: string;
}

const THEMES: Record<ThemeId, MockTheme> = {
  coral: {
    id: "coral",
    label: "Arc Coral",
    sidebarBg: "#FF8B84",
    sidebarText: "#2A0F0E",
    sidebarMuted: "rgba(42, 15, 14, 0.72)",
    sidebarPill: "rgba(255, 255, 255, 0.36)",
    dotColor: "rgba(42, 15, 14, 0.24)",
    activeTabBg: "#FFFFFF",
    activeTabText: "#161822",
    canvasBg: "#FFFFFF",
    canvasText: "#161822",
    canvasMuted: "#687082",
    borderSubtle: "rgba(17, 19, 27, 0.08)",
    highlightBg: "rgba(255, 214, 10, 0.26)",
    accent: "#3142FF",
  },
  "rose-pine": {
    id: "rose-pine",
    label: "Rosé Pine",
    sidebarBg: "#EDE7E1",
    sidebarText: "#474267",
    sidebarMuted: "#6F6A89",
    sidebarPill: "rgba(86, 148, 159, 0.14)",
    dotColor: "rgba(71, 66, 103, 0.24)",
    activeTabBg: "#FAF4ED",
    activeTabText: "#474267",
    canvasBg: "#FAF4ED",
    canvasText: "#474267",
    canvasMuted: "#7E7996",
    borderSubtle: "rgba(71, 66, 103, 0.1)",
    highlightBg: "rgba(234, 157, 52, 0.2)",
    accent: "#56949F",
  },
  "tokyo-night": {
    id: "tokyo-night",
    label: "Tokyo Night",
    sidebarBg: "#16161E",
    sidebarText: "#C0CAF5",
    sidebarMuted: "#7B85B0",
    sidebarPill: "rgba(122, 162, 247, 0.16)",
    dotColor: "rgba(192, 202, 245, 0.32)",
    activeTabBg: "#24283B",
    activeTabText: "#E0E6FF",
    canvasBg: "#1A1B26",
    canvasText: "#C0CAF5",
    canvasMuted: "#828BB8",
    borderSubtle: "rgba(192, 202, 245, 0.1)",
    highlightBg: "rgba(224, 175, 104, 0.2)",
    accent: "#7AA2F7",
  },
  catppuccin: {
    id: "catppuccin",
    label: "Catppuccin",
    sidebarBg: "#181825",
    sidebarText: "#CDD6F4",
    sidebarMuted: "#9399B2",
    sidebarPill: "rgba(203, 166, 247, 0.16)",
    dotColor: "rgba(205, 214, 244, 0.32)",
    activeTabBg: "#313244",
    activeTabText: "#EDF0FF",
    canvasBg: "#1E1E2E",
    canvasText: "#CDD6F4",
    canvasMuted: "#9399B2",
    borderSubtle: "rgba(205, 214, 244, 0.1)",
    highlightBg: "rgba(249, 226, 175, 0.18)",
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
    subtitle: "Berean Standard Bible (BSB)",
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
    subtitle: "Berean Standard Bible (BSB)",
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
    subtitle: "Berean Standard Bible (BSB)",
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
    <div className="mx-auto w-full max-w-[940px] px-4">
      <div
        className="overflow-hidden rounded-[20px] p-1.5 shadow-[0_32px_90px_-24px_rgba(17,19,27,0.42)] ring-1 ring-white/25 transition-colors duration-200"
        style={{ backgroundColor: theme.sidebarBg }}
      >
        <div className="grid min-h-[420px] grid-cols-1 overflow-hidden rounded-[14px] md:grid-cols-[232px_1fr]">
          <aside
            className="flex flex-col justify-between p-4 transition-colors duration-200"
            style={{
              backgroundColor: theme.sidebarBg,
              color: theme.sidebarText,
            }}
          >
            <div className="space-y-3">
              <div className="flex items-center justify-between">
                <div className="flex items-center gap-1.5">
                  <span
                    className="h-2.5 w-2.5 rounded-full transition-colors"
                    style={{ backgroundColor: theme.dotColor }}
                  />
                  <span
                    className="h-2.5 w-2.5 rounded-full transition-colors"
                    style={{ backgroundColor: theme.dotColor }}
                  />
                  <span
                    className="h-2.5 w-2.5 rounded-full transition-colors"
                    style={{ backgroundColor: theme.dotColor }}
                  />
                </div>
                <div
                  className="flex items-center gap-1.5"
                  style={{ color: theme.sidebarMuted }}
                >
                  <ChevronLeft className="h-3.5 w-3.5" strokeWidth={1.75} />
                  <ChevronRight className="h-3.5 w-3.5" strokeWidth={1.75} />
                  <RotateCw className="h-3 w-3" strokeWidth={1.75} />
                </div>
              </div>

              <div
                className="flex items-center gap-2 rounded-full px-3 py-1.5 text-xs"
                style={{ backgroundColor: theme.sidebarPill }}
              >
                <Search className="h-3.5 w-3.5 shrink-0" strokeWidth={1.75} style={{ color: theme.sidebarMuted }} />
                <input
                  type="text"
                  value={query}
                  onChange={(e) => setQuery(e.target.value)}
                  placeholder="Search verses"
                  aria-label="Filter preview verses"
                  className="w-full bg-transparent text-xs outline-none placeholder:text-current placeholder:opacity-70"
                  style={{ color: theme.sidebarText }}
                />
              </div>

              <div className="grid grid-cols-3 gap-1.5">
                {[
                  { icon: Flame, label: "Daily" },
                  { icon: Bookmark, label: "Saved" },
                  { icon: Maximize2, label: "Zen" },
                ].map(({ icon: Icon, label }) => (
                  <div
                    key={label}
                    className="flex flex-col items-center justify-center gap-1 rounded-xl py-2 text-xs font-medium"
                    style={{ backgroundColor: theme.sidebarPill }}
                  >
                    <Icon className="h-3.5 w-3.5" strokeWidth={1.6} />
                    <span className="text-[11px]">{label}</span>
                  </div>
                ))}
              </div>

              <div className="pt-1">
                <div
                  className="mb-1.5 px-2 text-xs font-medium"
                  style={{ color: theme.sidebarMuted }}
                >
                  Reading
                </div>
                <div className="space-y-0.5">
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
                        className="flex w-full items-center justify-between rounded-full px-3 py-2 text-left text-xs font-medium transition-colors duration-150"
                        style={{
                          backgroundColor: active ? theme.activeTabBg : "transparent",
                          color: active ? theme.activeTabText : theme.sidebarText,
                        }}
                      >
                        <span className="flex items-center gap-2">
                          <BookOpen className="h-3.5 w-3.5" strokeWidth={1.6} />
                          {item.label}
                        </span>
                        <span
                          className="font-mono text-[11px]"
                          style={{ color: active ? theme.canvasMuted : theme.sidebarMuted }}
                        >
                          {item.usfm}
                        </span>
                      </button>
                    );
                  })}
                </div>
              </div>

              <div
                className="flex items-center gap-2 border-t pt-3 text-xs"
                style={{
                  borderColor: theme.borderSubtle,
                  color: theme.sidebarMuted,
                }}
              >
                <Plus className="h-3.5 w-3.5" strokeWidth={1.75} />
                <span>YouVersion and BSB</span>
              </div>
            </div>

            <div className="mt-5 pt-2">
              <div
                className="mb-2 text-xs font-medium"
                style={{ color: theme.sidebarMuted }}
              >
                Omarchy theme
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
                      className="inline-flex items-center gap-1 rounded-full px-2.5 py-1 text-[11px] font-medium transition-colors duration-150"
                      style={{
                        backgroundColor: selected
                          ? theme.activeTabBg
                          : theme.sidebarPill,
                        color: selected ? theme.activeTabText : theme.sidebarText,
                      }}
                    >
                      {selected && <Check className="h-3 w-3" strokeWidth={2} />}
                      {t.label}
                    </button>
                  );
                })}
              </div>
            </div>
          </aside>

          <main
            className="flex flex-col justify-between p-6 transition-colors duration-200 sm:p-9"
            style={{
              backgroundColor: theme.canvasBg,
              color: theme.canvasText,
            }}
          >
            <div>
              <div
                className="mb-6 flex items-center justify-between border-b pb-3"
                style={{ borderColor: theme.borderSubtle }}
              >
                <span className="inline-flex items-center gap-2 text-xs font-semibold">
                  <SelahLogo
                    variant={
                      themeId === "tokyo-night" || themeId === "catppuccin"
                        ? "inverted"
                        : "brand"
                    }
                    className="h-4 w-4 shrink-0"
                  />
                  <span>Selah</span>
                  <span
                    className="font-mono text-xs font-normal"
                    style={{ color: theme.canvasMuted }}
                  >
                    {sample.usfm}
                  </span>
                </span>
                <div
                  className="flex items-center gap-3 text-xs"
                  style={{ color: theme.canvasMuted }}
                >
                  <span>BSB</span>
                  <span>18px Literata</span>
                </div>
              </div>

              <div className="mb-5">
                <h3 className="font-serif-scripture text-2xl font-medium tracking-tight sm:text-3xl">
                  {sample.label}
                </h3>
                <p
                  className="mt-1 text-xs"
                  style={{ color: theme.canvasMuted }}
                >
                  {sample.subtitle}
                </p>
              </div>

              <div className="space-y-3 font-serif-scripture text-[16px] leading-[1.78] sm:text-[17.5px]">
                {filteredVerses.length === 0 ? (
                  <p className="text-sm" style={{ color: theme.canvasMuted }}>
                    No verses match in this preview chapter.
                  </p>
                ) : (
                  filteredVerses.map((v) => (
                    <p
                      key={v.num}
                      className="rounded-lg px-2.5 py-1.5 transition-colors duration-150"
                      style={{
                        backgroundColor: v.highlighted
                          ? theme.highlightBg
                          : "transparent",
                      }}
                    >
                      <sup
                        className="mr-2 font-sans text-[11px] font-medium tabular-nums"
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

            <div
              className="mt-6 flex flex-wrap items-center justify-between gap-2 border-t pt-3 text-xs"
              style={{
                borderColor: theme.borderSubtle,
                color: theme.canvasMuted,
              }}
            >
              <span>Public Domain (CC0) Berean Standard Bible</span>
              <span className="font-mono text-[11px] tabular-nums">GTK4 Wayland</span>
            </div>
          </main>
        </div>
      </div>
    </div>
  );
}
