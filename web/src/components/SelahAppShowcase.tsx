"use client";

import { useState } from "react";
import {
  ChevronLeft,
  ChevronRight,
  HelpCircle,
  Maximize2,
  Minimize2,
  PanelLeft,
  Search,
} from "lucide-react";
import { SelahLogo } from "@/components/SelahLogo";

type ThemeId = "rose-pine" | "tokyo-night" | "catppuccin";

interface OmarchyMockTheme {
  id: ThemeId;
  label: string;
  isDark: boolean;
  windowBg: string;
  topbarBg: string;
  sidebarBg: string;
  pillBg: string;
  inputBg: string;
  text: string;
  muted: string;
  border: string;
  accent: string;
  accentText: string;
  rowActiveBg: string;
  highlightBg: string;
}

const THEMES: Record<ThemeId, OmarchyMockTheme> = {
  "rose-pine": {
    id: "rose-pine",
    label: "Rosé Pine Dawn",
    isDark: false,
    windowBg: "#faf4ed",
    topbarBg: "#f2e9e1",
    sidebarBg: "#f2e9e1",
    pillBg: "#e8dfd7",
    inputBg: "#faf4ed",
    text: "#575279",
    muted: "#797593",
    border: "rgba(87, 82, 121, 0.14)",
    accent: "#56949f",
    accentText: "#faf4ed",
    rowActiveBg: "rgba(86, 148, 159, 0.14)",
    highlightBg: "rgba(234, 157, 52, 0.22)",
  },
  "tokyo-night": {
    id: "tokyo-night",
    label: "Tokyo Night",
    isDark: true,
    windowBg: "#1a1b26",
    topbarBg: "#16161e",
    sidebarBg: "#16161e",
    pillBg: "#24283b",
    inputBg: "#1f2335",
    text: "#c0caf5",
    muted: "#828bb8",
    border: "rgba(192, 202, 245, 0.12)",
    accent: "#7aa2f7",
    accentText: "#16161e",
    rowActiveBg: "rgba(122, 162, 247, 0.18)",
    highlightBg: "rgba(224, 175, 104, 0.2)",
  },
  catppuccin: {
    id: "catppuccin",
    label: "Catppuccin Mocha",
    isDark: true,
    windowBg: "#1e1e2e",
    topbarBg: "#181825",
    sidebarBg: "#181825",
    pillBg: "#313244",
    inputBg: "#242536",
    text: "#cdd6f4",
    muted: "#9399b2",
    border: "rgba(205, 214, 244, 0.12)",
    accent: "#cba6f7",
    accentText: "#181825",
    rowActiveBg: "rgba(203, 166, 247, 0.18)",
    highlightBg: "rgba(249, 226, 175, 0.18)",
  },
};

interface BookRow {
  name: string;
  usfm: string;
  chapters: number;
  sampleId?: string;
}

const SIDEBAR_BOOKS: BookRow[] = [
  { name: "Genesis", usfm: "GEN", chapters: 50, sampleId: "gen-1" },
  { name: "Exodus", usfm: "EXO", chapters: 40 },
  { name: "Psalms", usfm: "PSA", chapters: 150, sampleId: "psa-23" },
  { name: "Proverbs", usfm: "PRO", chapters: 31 },
  { name: "Isaiah", usfm: "ISA", chapters: 66 },
  { name: "Matthew", usfm: "MAT", chapters: 28 },
  { name: "Mark", usfm: "MRK", chapters: 16 },
  { name: "Luke", usfm: "LUK", chapters: 24 },
  { name: "John", usfm: "JHN", chapters: 21, sampleId: "jhn-3" },
  { name: "Acts", usfm: "ACT", chapters: 28 },
  { name: "Romans", usfm: "ROM", chapters: 16, sampleId: "rom-8" },
  { name: "Hebrews", usfm: "HEB", chapters: 13 },
  { name: "Revelation", usfm: "REV", chapters: 22 },
];

interface ChapterSample {
  id: string;
  book: string;
  usfm: string;
  chapter: number;
  totalChapters: number;
  verses: { num: number; text: string; highlighted?: boolean }[];
}

const SAMPLES: ChapterSample[] = [
  {
    id: "jhn-3",
    book: "John",
    usfm: "JHN",
    chapter: 3,
    totalChapters: 21,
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
    totalChapters: 150,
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
    totalChapters: 16,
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
    totalChapters: 50,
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
  const [themeId, setThemeId] = useState<ThemeId>("rose-pine");
  const [sampleIdx, setSampleIdx] = useState(0);
  const [query, setQuery] = useState("");
  const [sidebarOpen, setSidebarOpen] = useState(true);
  const [zenMode, setZenMode] = useState(false);
  const [paragraphMode, setParagraphMode] = useState(true);
  const [fontSize, setFontSize] = useState(18);

  const theme = THEMES[themeId];
  const sample = SAMPLES[sampleIdx] ?? SAMPLES[0];

  const filteredVerses = query.trim()
    ? sample.verses.filter(
        (v) =>
          v.text.toLowerCase().includes(query.trim().toLowerCase()) ||
          `${sample.book} ${sample.chapter}:${v.num}`
            .toLowerCase()
            .includes(query.trim().toLowerCase())
      )
    : sample.verses;

  const showSidebar = sidebarOpen && !zenMode;

  const startCh = Math.max(1, sample.chapter - 4);
  const endCh = Math.min(sample.totalChapters, startCh + 8);
  const chapterStrip = Array.from(
    { length: endCh - startCh + 1 },
    (_, i) => startCh + i
  );

  const stepSample = (delta: number) => {
    setSampleIdx((i) => (i + delta + SAMPLES.length) % SAMPLES.length);
    setQuery("");
  };

  return (
    <div className="mx-auto w-full max-w-[1160px] px-4 sm:px-6">
      {/* Real GTK4 + libadwaita Selah desktop window */}
      <div
        className="overflow-hidden rounded-[12px] border shadow-[0_32px_90px_-24px_rgba(17,19,27,0.42)] transition-colors duration-200"
        style={{
          backgroundColor: theme.windowBg,
          borderColor: theme.border,
          color: theme.text,
        }}
      >
        {/* Top Header Bar (matches crates/selah-app/src/ui.rs) */}
        <div
          className="flex flex-wrap items-center justify-between gap-2 border-b px-3 py-2 text-xs transition-colors duration-200"
          style={{
            backgroundColor: theme.topbarBg,
            borderColor: theme.border,
          }}
        >
          <div className="flex items-center gap-1">
            <span className="mr-1 inline-flex items-center justify-center">
              <SelahLogo
                variant={theme.isDark ? "inverted" : "brand"}
                className="h-5 w-5 shrink-0"
              />
            </span>
            <button
              type="button"
              onClick={() => {
                setZenMode(false);
                setSidebarOpen((v) => !v);
              }}
              aria-label="Toggle sidebar"
              title="Toggle Sidebar (Ctrl+B)"
              className="rounded-md p-1.5 transition-colors hover:bg-black/5"
              style={{ color: theme.muted }}
            >
              <PanelLeft className="h-3.5 w-3.5" strokeWidth={1.75} />
            </button>
            <button
              type="button"
              onClick={() => stepSample(-1)}
              aria-label="Previous chapter"
              title="Previous Chapter ([)"
              className="rounded-md p-1.5 transition-colors hover:bg-black/5"
              style={{ color: theme.muted }}
            >
              <ChevronLeft className="h-3.5 w-3.5" strokeWidth={1.75} />
            </button>
            <button
              type="button"
              onClick={() => stepSample(1)}
              className="rounded-md px-2.5 py-1 text-xs font-medium transition-colors"
              style={{
                backgroundColor: theme.pillBg,
                color: theme.text,
              }}
              title="Switch chapter preview"
            >
              {sample.book} {sample.chapter} ▾
            </button>
            <button
              type="button"
              onClick={() => stepSample(1)}
              aria-label="Next chapter"
              title="Next Chapter (])"
              className="rounded-md p-1.5 transition-colors hover:bg-black/5"
              style={{ color: theme.muted }}
            >
              <ChevronRight className="h-3.5 w-3.5" strokeWidth={1.75} />
            </button>
          </div>

          <div
            className="flex min-w-[180px] max-w-[300px] flex-1 items-center gap-2 rounded-md border px-2.5 py-1"
            style={{
              backgroundColor: theme.inputBg,
              borderColor: theme.border,
            }}
          >
            <Search
              className="h-3.5 w-3.5 shrink-0"
              strokeWidth={1.75}
              style={{ color: theme.muted }}
            />
            <input
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="Search Scripture (/)…"
              aria-label="Search Scripture"
              className="w-full bg-transparent text-xs outline-none placeholder:text-current placeholder:opacity-60"
              style={{ color: theme.text }}
            />
          </div>

          <div className="flex items-center gap-1">
            <span
              className="rounded-md px-2 py-1 font-mono text-[11px] font-medium"
              style={{ backgroundColor: theme.pillBg, color: theme.text }}
            >
              BSB
            </span>
            <button
              type="button"
              onClick={() => setFontSize((s) => Math.max(14, s - 1))}
              aria-label="Smaller text"
              title="Smaller Text (Ctrl+-)"
              className="rounded-md px-1.5 py-1 text-xs font-medium transition-colors hover:bg-black/5"
              style={{ color: theme.muted }}
            >
              A-
            </button>
            <button
              type="button"
              onClick={() => setFontSize((s) => Math.min(22, s + 1))}
              aria-label="Larger text"
              title="Larger Text (Ctrl++)"
              className="rounded-md px-1.5 py-1 text-xs font-medium transition-colors hover:bg-black/5"
              style={{ color: theme.muted }}
            >
              A+
            </button>
            <button
              type="button"
              onClick={() => setParagraphMode((v) => !v)}
              aria-label="Toggle paragraph or verse-per-line mode"
              title="Toggle Paragraph / Verse-per-line Mode"
              className="rounded-md px-2 py-1 text-xs font-medium transition-colors"
              style={{
                backgroundColor: paragraphMode ? "transparent" : theme.pillBg,
                color: paragraphMode ? theme.muted : theme.text,
              }}
            >
              ¶
            </button>
            <button
              type="button"
              onClick={() => setZenMode((v) => !v)}
              aria-label="Toggle Zen mode"
              title="Zen Focus Mode (z)"
              className="rounded-md p-1.5 transition-colors hover:bg-black/5"
              style={{ color: zenMode ? theme.accent : theme.muted }}
            >
              {zenMode ? (
                <Minimize2 className="h-3.5 w-3.5" strokeWidth={1.75} />
              ) : (
                <Maximize2 className="h-3.5 w-3.5" strokeWidth={1.75} />
              )}
            </button>
            <span
              aria-hidden="true"
              className="hidden rounded-md px-1.5 py-1 text-xs sm:inline-flex"
              style={{ color: theme.muted }}
            >
              <HelpCircle className="h-3.5 w-3.5" strokeWidth={1.75} />
            </span>
          </div>
        </div>

        {/* Main Split Area: Left Books Sidebar + Right Scripture Canvas */}
        <div className="flex min-h-[480px] sm:min-h-[540px]">
          {showSidebar && (
            <aside
              className="hidden w-[244px] shrink-0 flex-col border-r transition-colors duration-200 md:flex"
              style={{
                backgroundColor: theme.sidebarBg,
                borderColor: theme.border,
              }}
            >
              <div
                className="px-4 pb-1 pt-3 text-[11px] font-medium"
                style={{ color: theme.muted }}
              >
                Books
              </div>
              <div className="flex-1 overflow-y-auto px-2 pb-3">
                {SIDEBAR_BOOKS.map((book) => {
                  const active = book.usfm === sample.usfm;
                  const interactiveIdx = book.sampleId
                    ? SAMPLES.findIndex((s) => s.id === book.sampleId)
                    : -1;
                  return (
                    <button
                      key={book.usfm}
                      type="button"
                      onClick={() => {
                        if (interactiveIdx >= 0) {
                          setSampleIdx(interactiveIdx);
                          setQuery("");
                        }
                      }}
                      className={`flex w-full items-center justify-between rounded-md px-2.5 py-1.5 text-left text-xs transition-colors duration-150 ${
                        interactiveIdx >= 0
                          ? "cursor-pointer"
                          : "cursor-default opacity-75"
                      }`}
                      style={{
                        backgroundColor: active
                          ? theme.rowActiveBg
                          : "transparent",
                        color: active ? theme.text : theme.muted,
                        fontWeight: active ? 500 : 400,
                      }}
                    >
                      <span>{book.name}</span>
                      <span className="font-mono text-[11px] tabular-nums opacity-75">
                        {book.chapters}
                      </span>
                    </button>
                  );
                })}
              </div>
            </aside>
          )}

          {/* Reading Canvas (adw::Clamp 720px centered) */}
          <main className="flex-1 overflow-y-auto px-6 py-8 text-left sm:px-12 sm:py-10">
            <div className="mx-auto max-w-[720px]">
              <h3
                className="font-serif-scripture text-[28px] font-medium tracking-tight sm:text-[32px]"
                style={{ color: theme.text }}
              >
                {sample.book} {sample.chapter}
              </h3>

              {/* Chapter Quick-Strip (matches ui.rs FlowBox) */}
              <div className="mt-3 flex flex-wrap gap-1">
                {chapterStrip.map((c) => {
                  const isCurrent = c === sample.chapter;
                  return (
                    <span
                      key={c}
                      className="inline-flex h-7 min-w-7 items-center justify-center rounded-md px-1.5 text-xs font-medium tabular-nums"
                      style={{
                        backgroundColor: isCurrent
                          ? theme.accent
                          : "transparent",
                        color: isCurrent ? theme.accentText : theme.muted,
                      }}
                    >
                      {c}
                    </span>
                  );
                })}
              </div>

              {/* Scripture Text in Literata */}
              {filteredVerses.length === 0 ? (
                <p
                  className="mt-6 text-sm"
                  style={{ color: theme.muted }}
                >
                  No verses match in {sample.book} {sample.chapter}.
                </p>
              ) : paragraphMode ? (
                <p
                  className="mt-6 font-serif-scripture leading-[1.82]"
                  style={{ fontSize: `${fontSize}px`, color: theme.text }}
                >
                  {filteredVerses.map((v, idx) => (
                    <span
                      key={v.num}
                      className="rounded px-0.5 py-0.5 transition-colors duration-150"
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
                      {idx < filteredVerses.length - 1 ? " " : ""}
                    </span>
                  ))}
                </p>
              ) : (
                <div
                  className="mt-6 space-y-3 font-serif-scripture leading-[1.78]"
                  style={{ fontSize: `${fontSize}px`, color: theme.text }}
                >
                  {filteredVerses.map((v) => (
                    <p
                      key={v.num}
                      className="rounded-md px-2 py-1 transition-colors duration-150"
                      style={{
                        backgroundColor: v.highlighted
                          ? theme.highlightBg
                          : "transparent",
                      }}
                    >
                      <sup
                        className="mr-2 font-sans text-[11px] font-medium tabular-nums"
                        style={{ color: theme.muted }}
                      >
                        {v.num}
                      </sup>
                      {v.text}
                    </p>
                  ))}
                </div>
              )}
            </div>
          </main>
        </div>
      </div>

      {/* Quiet Omarchy theme switcher outside the app window */}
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
