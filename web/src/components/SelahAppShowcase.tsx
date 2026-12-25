"use client";

import { useState } from "react";
import {
  Bookmark,
  ChevronDown,
  ChevronLeft,
  ChevronRight,
  Clock,
  Globe,
  Highlighter,
  MoreHorizontal,
  PanelLeft,
  Search,
  StickyNote,
  Volume2,
} from "lucide-react";
import { SelahLogo } from "@/components/SelahLogo";

type ThemeId = "pure-light" | "pure-dark" | "tokyo-night";

interface SelahPreviewTheme {
  id: ThemeId;
  label: string;
  isDark: boolean;
  windowBg: string;
  topbarBg: string;
  sidebarBg: string;
  pillBg: string;
  text: string;
  muted: string;
  border: string;
  accent: string;
  rowActiveBg: string;
  highlightBg: string;
  arrowBg: string;
}

const THEMES: Record<ThemeId, SelahPreviewTheme> = {
  "pure-light": {
    id: "pure-light",
    label: "Pure Light",
    isDark: false,
    windowBg: "#ffffff",
    topbarBg: "#ffffff",
    sidebarBg: "#f8f9fa",
    pillBg: "#f1f3f5",
    text: "#000000",
    muted: "#5f6672",
    border: "#eceef2",
    accent: "#11131b",
    rowActiveBg: "rgba(0, 0, 0, 0.06)",
    highlightBg: "#fff3b0",
    arrowBg: "#ffffff",
  },
  "pure-dark": {
    id: "pure-dark",
    label: "Pure Dark",
    isDark: true,
    windowBg: "#0e1117",
    topbarBg: "#0e1117",
    sidebarBg: "#131720",
    pillBg: "#1c2230",
    text: "#f3f5f8",
    muted: "#959eab",
    border: "#222836",
    accent: "#f3f5f8",
    rowActiveBg: "rgba(255, 255, 255, 0.08)",
    highlightBg: "#4a3f1a",
    arrowBg: "#181d29",
  },
  "tokyo-night": {
    id: "tokyo-night",
    label: "Tokyo Night (Omarchy)",
    isDark: true,
    windowBg: "#1a1b26",
    topbarBg: "#16161e",
    sidebarBg: "#16161e",
    pillBg: "#24283b",
    text: "#c0caf5",
    muted: "#828bb8",
    border: "rgba(192, 202, 245, 0.12)",
    accent: "#7aa2f7",
    rowActiveBg: "rgba(122, 162, 247, 0.16)",
    highlightBg: "rgba(224, 175, 104, 0.24)",
    arrowBg: "#24283b",
  },
};

interface BookRow {
  name: string;
  usfm: string;
  chapters: number;
  testament: "OT" | "NT";
  sampleId?: string;
}

const SIDEBAR_BOOKS: BookRow[] = [
  { name: "Genesis", usfm: "GEN", chapters: 50, testament: "OT", sampleId: "gen-1" },
  { name: "Psalms", usfm: "PSA", chapters: 150, testament: "OT", sampleId: "psa-23" },
  { name: "Proverbs", usfm: "PRO", chapters: 31, testament: "OT" },
  { name: "Isaiah", usfm: "ISA", chapters: 66, testament: "OT" },
  { name: "Matthew", usfm: "MAT", chapters: 28, testament: "NT" },
  { name: "Mark", usfm: "MRK", chapters: 16, testament: "NT" },
  { name: "Luke", usfm: "LUK", chapters: 24, testament: "NT" },
  { name: "John", usfm: "JHN", chapters: 21, testament: "NT", sampleId: "jhn-3" },
  { name: "Acts", usfm: "ACT", chapters: 28, testament: "NT" },
  { name: "Romans", usfm: "ROM", chapters: 16, testament: "NT", sampleId: "rom-8" },
  { name: "Philippians", usfm: "PHP", chapters: 4, testament: "NT" },
  { name: "Revelation", usfm: "REV", chapters: 22, testament: "NT" },
];

interface ChapterSample {
  id: string;
  book: string;
  usfm: string;
  chapter: number;
  heading: string;
  verses: { num: number; text: string; highlighted?: boolean }[];
}

const SAMPLES: ChapterSample[] = [
  {
    id: "jhn-3",
    book: "John",
    usfm: "JHN",
    chapter: 3,
    heading: "For God So Loved the World",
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
    id: "psa-23",
    book: "Psalms",
    usfm: "PSA",
    chapter: 23,
    heading: "The LORD Is My Shepherd",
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
    id: "rom-8",
    book: "Romans",
    usfm: "ROM",
    chapter: 8,
    heading: "More Than Conquerors",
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
  {
    id: "gen-1",
    book: "Genesis",
    usfm: "GEN",
    chapter: 1,
    heading: "The Creation",
    verses: [
      {
        num: 1,
        text: "In the beginning God created the heavens and the earth.",
        highlighted: true,
      },
      {
        num: 2,
        text: "Now the earth was formless and void, and darkness was over the surface of the deep. And the Spirit of God was hovering over the surface of the waters.",
      },
      {
        num: 3,
        text: "And God said, “Let there be light,” and there was light.",
      },
      {
        num: 4,
        text: "And God saw that the light was good, and He separated the light from the darkness.",
      },
    ],
  },
];

export function SelahAppShowcase() {
  const [themeId, setThemeId] = useState<ThemeId>("pure-light");
  const [sampleIdx, setSampleIdx] = useState(0);
  const [sidebarOpen, setSidebarOpen] = useState(true);
  const [otOpen, setOtOpen] = useState(false);
  const [ntOpen, setNtOpen] = useState(true);
  const [fontSize, setFontSize] = useState(18);
  const [selectedVerse, setSelectedVerse] = useState<number | null>(null);

  const theme = THEMES[themeId];
  const sample = SAMPLES[sampleIdx] ?? SAMPLES[0];

  const stepSample = (delta: number) => {
    setSampleIdx((i) => (i + delta + SAMPLES.length) % SAMPLES.length);
    setSelectedVerse(null);
  };

  const otBooks = SIDEBAR_BOOKS.filter((b) => b.testament === "OT");
  const ntBooks = SIDEBAR_BOOKS.filter((b) => b.testament === "NT");

  return (
    <div className="mx-auto w-full max-w-[1160px] px-4 sm:px-6">
      {/* Native GTK4 + libadwaita Selah v2 desktop window */}
      <div
        className="overflow-hidden rounded-[12px] border shadow-[0_32px_90px_-24px_rgba(17,19,27,0.42)] transition-colors duration-200"
        style={{
          backgroundColor: theme.windowBg,
          borderColor: theme.border,
          color: theme.text,
        }}
      >
        {/* Minimal 5-Control Topbar (matches crates/selah-app/src/ui/mod.rs) */}
        <div
          className="flex items-center justify-between gap-2 border-b px-3 py-2 text-xs transition-colors duration-200"
          style={{
            backgroundColor: theme.topbarBg,
            borderColor: theme.border,
          }}
        >
          <div className="flex items-center gap-1.5">
            <span className="mr-0.5 inline-flex items-center justify-center">
              <SelahLogo
                variant={theme.isDark ? "inverted" : "brand"}
                className="h-5 w-5 shrink-0"
              />
            </span>
            <button
              type="button"
              onClick={() => setSidebarOpen((v) => !v)}
              aria-label="Toggle sidebar"
              title="Toggle Sidebar (Ctrl+B)"
              className="rounded-md p-1.5 transition-colors hover:bg-black/5"
              style={{ color: theme.muted }}
            >
              <PanelLeft className="h-3.5 w-3.5" strokeWidth={1.75} />
            </button>
            <button
              type="button"
              onClick={() => stepSample(1)}
              className="inline-flex items-center gap-1.5 rounded-full px-3 py-1 text-xs font-medium transition-colors"
              style={{
                backgroundColor: theme.pillBg,
                color: theme.text,
              }}
              title="Book & Chapter Picker"
            >
              <span>
                {sample.book} {sample.chapter}
              </span>
              <ChevronDown className="h-3 w-3 opacity-60" strokeWidth={2} />
            </button>
          </div>

          <div className="flex items-center gap-1">
            <button
              type="button"
              onClick={() =>
                setFontSize((s) => (s >= 21 ? 16 : s + 1))
              }
              aria-label="Appearance and custom fonts"
              title="Appearance & Custom Fonts (Aa)"
              className="rounded-md px-2 py-1 text-xs font-medium transition-colors hover:bg-black/5"
              style={{ color: theme.text }}
            >
              Aa
            </button>
            <span
              className="inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-[11px] font-medium"
              style={{ backgroundColor: theme.pillBg, color: theme.text }}
              title="Versions & Languages (YouVersion API)"
            >
              <Globe className="h-3 w-3 opacity-70" strokeWidth={1.75} />
              <span>BSB</span>
            </span>
            <span
              className="rounded-md p-1.5"
              style={{ color: theme.muted }}
              title="Search Modal (Ctrl+K or /)"
            >
              <Search className="h-3.5 w-3.5" strokeWidth={1.75} />
            </span>
            <span
              className="hidden rounded-md p-1.5 sm:inline-flex"
              style={{ color: theme.muted }}
              title="Audio Bible"
            >
              <Volume2 className="h-3.5 w-3.5" strokeWidth={1.75} />
            </span>
            <span
              className="hidden rounded-md p-1.5 sm:inline-flex"
              style={{ color: theme.muted }}
              title="More (Verse of the Day, Zen, Shortcuts)"
            >
              <MoreHorizontal className="h-3.5 w-3.5" strokeWidth={1.75} />
            </span>
          </div>
        </div>

        {/* Main Split Area: Rasmic-inspired Sidebar + Centered Scripture Canvas */}
        <div className="flex min-h-[490px] sm:min-h-[550px]">
          {sidebarOpen && (
            <aside
              className="hidden w-[252px] shrink-0 flex-col border-r transition-colors duration-200 md:flex"
              style={{
                backgroundColor: theme.sidebarBg,
                borderColor: theme.border,
              }}
            >
              {/* Study Section */}
              <div className="px-3 pt-3">
                <div
                  className="px-2 pb-1 text-[10px] font-semibold uppercase tracking-[0.06em]"
                  style={{ color: theme.muted }}
                >
                  Study
                </div>
                <div className="space-y-0.5 text-xs">
                  {[
                    { icon: Bookmark, label: "Bookmarks", count: "4" },
                    { icon: Highlighter, label: "Highlights", count: "12" },
                    { icon: StickyNote, label: "Notes", count: "3" },
                    { icon: Clock, label: "History", count: "8" },
                  ].map((item) => (
                    <div
                      key={item.label}
                      className="flex items-center justify-between rounded-md px-2 py-1.5"
                      style={{ color: theme.muted }}
                    >
                      <span className="inline-flex items-center gap-2">
                        <item.icon className="h-3.5 w-3.5 opacity-80" strokeWidth={1.75} />
                        <span>{item.label}</span>
                      </span>
                      <span className="font-mono text-[10px] tabular-nums opacity-70">
                        {item.count}
                      </span>
                    </div>
                  ))}
                </div>
              </div>

              {/* Collapsible Old & New Testament Books */}
              <div className="mt-3 flex-1 overflow-y-auto px-3 pb-3">
                <div
                  className="px-2 pb-1 text-[10px] font-semibold uppercase tracking-[0.06em]"
                  style={{ color: theme.muted }}
                >
                  Books
                </div>

                {/* Old Testament Accordion */}
                <button
                  type="button"
                  onClick={() => setOtOpen((v) => !v)}
                  className="flex w-full items-center justify-between rounded-md px-2 py-1.5 text-left text-xs font-medium"
                  style={{ color: theme.text }}
                >
                  <span>Old Testament</span>
                  <span className="inline-flex items-center gap-1 font-mono text-[10px] opacity-60">
                    39
                    <ChevronDown
                      className={`h-3 w-3 transition-transform ${otOpen ? "rotate-0" : "-rotate-90"}`}
                    />
                  </span>
                </button>
                {otOpen && (
                  <div className="mb-1 space-y-0.5 pl-1">
                    {otBooks.map((book) => {
                      const active = book.usfm === sample.usfm;
                      const idx = book.sampleId
                        ? SAMPLES.findIndex((s) => s.id === book.sampleId)
                        : -1;
                      return (
                        <button
                          key={book.usfm}
                          type="button"
                          onClick={() => {
                            if (idx >= 0) {
                              setSampleIdx(idx);
                              setSelectedVerse(null);
                            }
                          }}
                          className={`flex w-full items-center justify-between rounded-md px-2 py-1 text-left text-xs ${
                            idx >= 0 ? "cursor-pointer" : "cursor-default opacity-65"
                          }`}
                          style={{
                            backgroundColor: active ? theme.rowActiveBg : "transparent",
                            color: active ? theme.text : theme.muted,
                            fontWeight: active ? 500 : 400,
                          }}
                        >
                          <span>{book.name}</span>
                          <span className="font-mono text-[10px] tabular-nums opacity-60">
                            {book.chapters}
                          </span>
                        </button>
                      );
                    })}
                  </div>
                )}

                {/* New Testament Accordion */}
                <button
                  type="button"
                  onClick={() => setNtOpen((v) => !v)}
                  className="mt-1 flex w-full items-center justify-between rounded-md px-2 py-1.5 text-left text-xs font-medium"
                  style={{ color: theme.text }}
                >
                  <span>New Testament</span>
                  <span className="inline-flex items-center gap-1 font-mono text-[10px] opacity-60">
                    27
                    <ChevronDown
                      className={`h-3 w-3 transition-transform ${ntOpen ? "rotate-0" : "-rotate-90"}`}
                    />
                  </span>
                </button>
                {ntOpen && (
                  <div className="space-y-0.5 pl-1">
                    {ntBooks.map((book) => {
                      const active = book.usfm === sample.usfm;
                      const idx = book.sampleId
                        ? SAMPLES.findIndex((s) => s.id === book.sampleId)
                        : -1;
                      return (
                        <button
                          key={book.usfm}
                          type="button"
                          onClick={() => {
                            if (idx >= 0) {
                              setSampleIdx(idx);
                              setSelectedVerse(null);
                            }
                          }}
                          className={`flex w-full items-center justify-between rounded-md px-2 py-1 text-left text-xs ${
                            idx >= 0 ? "cursor-pointer" : "cursor-default opacity-65"
                          }`}
                          style={{
                            backgroundColor: active ? theme.rowActiveBg : "transparent",
                            color: active ? theme.text : theme.muted,
                            fontWeight: active ? 500 : 400,
                          }}
                        >
                          <span>{book.name}</span>
                          <span className="font-mono text-[10px] tabular-nums opacity-60">
                            {book.chapters}
                          </span>
                        </button>
                      );
                    })}
                  </div>
                )}
              </div>
            </aside>
          )}

          {/* Reading Canvas with Floating Vertically-Centered Prev / Next Arrows */}
          <main className="relative flex-1 overflow-y-auto px-10 py-10 text-left sm:px-16 sm:py-12">
            {/* Floating Left Arrow */}
            <button
              type="button"
              onClick={() => stepSample(-1)}
              aria-label="Previous chapter"
              title="Previous Chapter ([)"
              className="absolute left-3 top-1/2 hidden h-10 w-10 -translate-y-1/2 items-center justify-center rounded-full border shadow-sm transition-transform hover:scale-105 sm:inline-flex"
              style={{
                backgroundColor: theme.arrowBg,
                borderColor: theme.border,
                color: theme.muted,
              }}
            >
              <ChevronLeft className="h-4 w-4" strokeWidth={1.75} />
            </button>

            {/* Floating Right Arrow */}
            <button
              type="button"
              onClick={() => stepSample(1)}
              aria-label="Next chapter"
              title="Next Chapter (])"
              className="absolute right-3 top-1/2 hidden h-10 w-10 -translate-y-1/2 items-center justify-center rounded-full border shadow-sm transition-transform hover:scale-105 sm:inline-flex"
              style={{
                backgroundColor: theme.arrowBg,
                borderColor: theme.border,
                color: theme.muted,
              }}
            >
              <ChevronRight className="h-4 w-4" strokeWidth={1.75} />
            </button>

            <div className="mx-auto max-w-[660px]">
              {/* Centered Book Title + Hairline Rule */}
              <div className="text-center">
                <h3
                  className="font-serif-scripture text-[28px] font-semibold tracking-tight sm:text-[32px]"
                  style={{ color: theme.text }}
                >
                  {sample.book}
                </h3>
                <div
                  className="mx-auto mt-2.5 h-[2px] w-10 rounded-full"
                  style={{ backgroundColor: theme.border }}
                />
              </div>

              {/* Section Heading */}
              <p
                className="mt-7 font-serif-scripture text-sm font-semibold"
                style={{ color: theme.text }}
              >
                {sample.heading}
              </p>

              {/* Flowing Scripture Paragraph with Drop-Cap Chapter Number */}
              <div
                className="mt-3 font-serif-scripture leading-[1.85]"
                style={{ fontSize: `${fontSize}px`, color: theme.text }}
              >
                <span
                  className="float-left mr-2.5 mt-1 font-sans text-[44px] font-semibold leading-[0.85] tabular-nums"
                  style={{ color: theme.muted, opacity: 0.45 }}
                >
                  {sample.chapter}
                </span>
                {sample.verses.map((v, idx) => {
                  const isSelected = selectedVerse === v.num;
                  return (
                    <span
                      key={v.num}
                      onClick={() =>
                        setSelectedVerse(isSelected ? null : v.num)
                      }
                      className={`cursor-pointer rounded px-0.5 py-0.5 transition-colors duration-150 ${
                        isSelected ? "underline decoration-dotted underline-offset-4" : ""
                      }`}
                      style={{
                        backgroundColor: v.highlighted
                          ? theme.highlightBg
                          : "transparent",
                      }}
                    >
                      <sup
                        className="mr-1 font-sans text-[11px] font-medium tabular-nums"
                        style={{ color: theme.muted }}
                      >
                        {v.num}
                      </sup>
                      {v.text}
                      {idx < sample.verses.length - 1 ? " " : ""}
                    </span>
                  );
                })}
              </div>

              {/* Cursor-Anchored Selection Bar Hint when a verse is clicked */}
              {selectedVerse !== null && (
                <div
                  className="mt-5 inline-flex items-center gap-2 rounded-full border px-3 py-1.5 text-xs shadow-sm"
                  style={{
                    backgroundColor: theme.arrowBg,
                    borderColor: theme.border,
                    color: theme.text,
                  }}
                >
                  <span className="font-mono text-[11px]" style={{ color: theme.muted }}>
                    {sample.book} {sample.chapter}:{selectedVerse}
                  </span>
                  <span className="h-3 w-px" style={{ backgroundColor: theme.border }} />
                  {["#4CAF50", "#9C27B0", "#FFC107", "#2196F3", "#FF9800", "#E91E63"].map(
                    (swatch) => (
                      <span
                        key={swatch}
                        className="h-3.5 w-3.5 rounded-full"
                        style={{ backgroundColor: swatch }}
                      />
                    )
                  )}
                </div>
              )}
            </div>
          </main>
        </div>
      </div>

      {/* Quiet Theme Switcher outside the app window */}
      <div className="mt-4 flex flex-wrap items-center justify-center gap-2">
        {(Object.keys(THEMES) as ThemeId[]).map((id) => {
          const t = THEMES[id];
          const selected = id === themeId;
          return (
            <button
              key={id}
              type="button"
              onClick={() => setThemeId(id)}
              className={`rounded-full px-3.5 py-1.5 text-xs font-medium transition-colors duration-150 ${
                selected
                  ? "bg-white text-[#192064] shadow-sm"
                  : "bg-white/12 text-white/85 ring-1 ring-white/20 hover:bg-white/20 hover:text-white"
              }`}
            >
              {t.label}
            </button>
          );
        })}
      </div>
    </div>
  );
}
