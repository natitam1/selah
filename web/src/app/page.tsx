import {
  ArrowRight,
  Cpu,
  Github,
  Globe,
  Keyboard,
  Lock,
  Palette,
  Terminal,
  Zap,
} from "lucide-react";
import { SelahAppShowcase } from "@/components/SelahAppShowcase";
import { InstallTabs } from "@/components/InstallTabs";
import { SelahLogo } from "@/components/SelahLogo";

const SHORTCUTS = [
  { key: "Ctrl + K", desc: "Jump to any book, chapter, or verse" },
  { key: "/", desc: "Sub-2ms offline FTS5 full-text search" },
  { key: "[  /  ]", desc: "Step to previous or next chapter" },
  { key: "j  /  k", desc: "Vim-style smooth reading scroll" },
  { key: "z", desc: "Distraction-free Zen reading mode" },
  { key: "Ctrl + B", desc: "Toggle 66-book navigation sidebar" },
  { key: "Ctrl + / -", desc: "Scale serif typography live" },
  { key: "?", desc: "Open keyboard shortcuts overlay" },
];

export default function HomePage() {
  return (
    <div className="min-h-screen bg-white text-[#161822]">
      {/* Outer white gallery frame matching the Arc landing page */}
      <div className="mx-auto max-w-[1380px] px-3 pt-3 sm:px-6 sm:pt-5">
        {/* Cobalt Blue Textured Hero Card */}
        <section className="cobalt-grain relative overflow-hidden rounded-t-[26px] rounded-b-[26px] pb-16 text-white shadow-[0_24px_60px_-20px_rgba(54,70,255,0.45)] sm:pb-24">
          {/* Top Navigation Bar */}
          <header className="mx-auto flex max-w-[1160px] items-center justify-between px-6 py-5 sm:px-10">
            <div className="flex items-center gap-7">
              <a
                href="#"
                className="flex items-center gap-2.5 text-sm font-bold tracking-tight text-white"
              >
                <span className="flex h-8 w-8 items-center justify-center rounded-lg bg-white shadow-sm ring-1 ring-white/40">
                  <SelahLogo className="h-5 w-5" />
                </span>
                <span>Selah</span>
              </a>

              <nav className="hidden items-center gap-6 text-xs font-medium text-white/85 md:flex">
                <a href="#features" className="transition hover:text-white">
                  Features
                </a>
                <a href="#omarchy" className="transition hover:text-white">
                  Omarchy
                </a>
                <a href="#youversion" className="transition hover:text-white">
                  YouVersion API
                </a>
                <a href="#shortcuts" className="transition hover:text-white">
                  Shortcuts
                </a>
                <a href="#install" className="transition hover:text-white">
                  Open Source
                </a>
              </nav>
            </div>

            <a
              href="#install"
              className="rounded-lg bg-white px-4 py-2 text-xs font-semibold text-[#232B7A] shadow-sm transition hover:bg-white/92"
            >
              Install for Omarchy
            </a>
          </header>

          {/* Centered Editorial Quote Headline */}
          <div className="relative mx-auto mt-8 max-w-[780px] px-6 text-center sm:mt-12">
            <h1 className="relative mx-auto max-w-[680px] text-[36px] font-extrabold leading-[1.08] tracking-[-0.03em] text-white sm:text-[54px] md:text-[60px]">
              <span
                aria-hidden="true"
                className="mr-1 inline-block text-white/30"
              >
                &ldquo;
              </span>
              Selah is the Bible app Omarchy has been waiting for.
              <span
                aria-hidden="true"
                className="ml-1 inline-block text-white/30"
              >
                &rdquo;
              </span>
            </h1>

            <p className="mt-4 text-[11px] font-bold uppercase tracking-[0.24em] text-white/80">
              RUST NATIVE &middot; WAYLAND &middot; OPEN SOURCE
            </p>

            {/* Dual Pill CTAs + Rotated Circular Stamp Badge */}
            <div className="relative mt-7 flex flex-wrap items-center justify-center gap-3.5">
              <a
                href="#install"
                className="inline-flex items-center gap-2 rounded-xl bg-white px-5 py-3 text-xs font-bold text-[#1B2268] shadow-md transition hover:-translate-y-0.5 hover:bg-white/95 sm:text-sm"
              >
                <Terminal className="h-4 w-4 text-[#3646FF]" />
                Install for Omarchy
              </a>

              <a
                href="https://github.com/natnael-eyuel-dev/selah"
                target="_blank"
                rel="noreferrer"
                className="inline-flex items-center gap-2 rounded-xl bg-[#2430C9] px-5 py-3 text-xs font-bold text-white ring-1 ring-white/20 shadow-md transition hover:-translate-y-0.5 hover:bg-[#1E29B5] sm:text-sm"
              >
                <Github className="h-4 w-4" />
                View Source on GitHub
              </a>

              {/* Tilted circular dashed stamp badge mirroring the Arc screenshot */}
              <div
                aria-hidden="true"
                className="pointer-events-none hidden rotate-[12deg] flex-col items-center justify-center rounded-full border border-dashed border-white/55 px-3 py-3 text-center text-[8px] font-bold uppercase tracking-[0.14em] text-white/85 md:absolute md:-right-4 md:-top-8 md:flex md:h-24 md:w-24 lg:right-4"
              >
                <span>NOW AVAILABLE</span>
                <SelahLogo className="my-1 h-4 w-4 text-white/90" variant="stamp" />
                <span>ON OMARCHY</span>
              </div>
            </div>
          </div>

          {/* Interactive Framed Desktop App Showcase */}
          <div className="mt-12 sm:mt-16">
            <SelahAppShowcase />
          </div>
        </section>
      </div>

      {/* Below-the-fold Editorial Sections */}
      <section
        id="features"
        className="mx-auto max-w-[1120px] px-6 py-20 sm:py-28"
      >
        <div className="mx-auto max-w-2xl text-center">
          <p className="text-xs font-bold uppercase tracking-[0.2em] text-[#3646FF]">
            Engineered Without Compromise
          </p>
          <h2 className="mt-3 text-3xl font-extrabold tracking-tight text-[#161822] sm:text-4xl">
            Quiet on the surface. Pure Rust underneath.
          </h2>
          <p className="mt-4 text-base leading-relaxed text-[#525866]">
            No Electron. No Chromium RAM tax. No social feeds or forced logins.
            Selah opens straight into Scripture in milliseconds and speaks
            Wayland natively.
          </p>
        </div>

        <div className="mt-14 grid gap-6 sm:grid-cols-2 lg:grid-cols-3">
          {[
            {
              icon: Zap,
              title: "Sub-2ms Offline FTS5 Search",
              desc: "Ships with the complete 66-book public-domain Berean Standard Bible (BSB) indexed in SQLite FTS5. Search all 31,086 verses instantly with zero internet.",
            },
            {
              icon: Palette,
              title: "Live Omarchy Theme & Rounding",
              desc: "Watches ~/.local/state/omarchy/current/theme/colors.toml and Hyprland's socket2 event stream. Switch Omarchy themes and watch Selah re-skin live.",
            },
            {
              icon: Globe,
              title: "Official YouVersion Platform API",
              desc: "Connect your free YouVersion App Key to browse licensed translations, fetch Verse of the Day, and respect publisher Cache-Control rules cleanly.",
            },
            {
              icon: Lock,
              title: "Zero Unsafe Rust & OS Keyring",
              desc: "Compiled with #![forbid(unsafe_code)], strict rustls TLS, atomic SQLite WAL study storage, and Linux Secret Service (oo7) key storage.",
            },
            {
              icon: Terminal,
              title: "Headless CLI & Agent Ready",
              desc: "Query passages, FTS5 search, or Verse of the Day directly from your terminal or AI agents with --json output and zero display needed.",
            },
            {
              icon: Cpu,
              title: "Native GTK4 + Pango Typography",
              desc: "Crisp serif rendering with Literata, superscript verse numbers, paragraph or verse-per-line modes, RTL support, and native Wayland text selection.",
            },
          ].map(({ icon: Icon, title, desc }) => (
            <div
              key={title}
              className="rounded-2xl border border-black/8 bg-[#FAF6F0]/65 p-6 transition hover:border-[#3646FF]/35 hover:bg-white hover:shadow-lg"
            >
              <div className="flex h-10 w-10 items-center justify-center rounded-xl bg-[#3646FF]/10 text-[#3646FF]">
                <Icon className="h-5 w-5" />
              </div>
              <h3 className="mt-4 text-base font-bold text-[#161822]">
                {title}
              </h3>
              <p className="mt-2 text-sm leading-relaxed text-[#525866]">
                {desc}
              </p>
            </div>
          ))}
        </div>
      </section>

      {/* Omarchy + YouVersion Deep Split */}
      <section
        id="omarchy"
        className="border-y border-black/8 bg-[#FAF6F0] py-20 sm:py-24"
      >
        <div className="mx-auto grid max-w-[1120px] gap-10 px-6 lg:grid-cols-2 lg:items-center">
          <div>
            <p className="text-xs font-bold uppercase tracking-[0.2em] text-[#3646FF]">
              First-Class Omarchy Citizen
            </p>
            <h2 className="mt-3 text-3xl font-extrabold tracking-tight text-[#161822]">
              Built for Hyprland, keyboards, and calm focus.
            </h2>
            <p className="mt-4 text-base leading-relaxed text-[#525866]">
              Selah follows Omarchy&apos;s exact desktop conventions: event-driven
              theme watching (never polling), sharp corners when Hyprland{" "}
              <code className="rounded bg-black/5 px-1.5 py-0.5 font-mono text-xs">
                decoration:rounding
              </code>{" "}
              is 0, live font scaling from{" "}
              <code className="rounded bg-black/5 px-1.5 py-0.5 font-mono text-xs">
                shell.toml
              </code>
              , and instant launch from{" "}
              <code className="rounded bg-black/5 px-1.5 py-0.5 font-mono text-xs">
                Super + Space
              </code>
              .
            </p>
          </div>

          <div
            id="youversion"
            className="rounded-2xl border border-black/10 bg-white p-7 shadow-sm"
          >
            <div className="flex items-center gap-2 text-xs font-bold uppercase tracking-wider text-[#3646FF]">
              <Globe className="h-4 w-4" />
              YouVersion Platform API v1
            </div>
            <h3 className="mt-2 text-xl font-bold text-[#161822]">
              Offline-first BSB + Live YouVersion Catalog
            </h3>
            <p className="mt-2.5 text-sm leading-relaxed text-[#525866]">
              Works out of the box with the public-domain Berean Standard Bible.
              When you add a free non-commercial App Key from{" "}
              <a
                href="https://platform.youversion.com"
                target="_blank"
                rel="noreferrer"
                className="font-semibold text-[#3646FF] underline underline-offset-2"
              >
                platform.youversion.com
              </a>
              , Selah unlocks official{" "}
              <code className="font-mono text-xs">api.youversion.com/v1</code>{" "}
              translations, Verse of the Day, and publisher-compliant{" "}
              <code className="font-mono text-xs">Cache-Control</code> caching.
            </p>
            <div className="mt-5 flex items-center gap-2 text-xs font-semibold text-[#161822]">
              <span>Stored securely in Linux Secret Service (oo7)</span>
              <ArrowRight className="h-3.5 w-3.5 text-[#3646FF]" />
            </div>
          </div>
        </div>
      </section>

      {/* Keyboard-First Shortcuts Grid */}
      <section
        id="shortcuts"
        className="mx-auto max-w-[1120px] px-6 py-20 sm:py-24"
      >
        <div className="flex flex-col items-start justify-between gap-4 sm:flex-row sm:items-end">
          <div>
            <div className="flex items-center gap-2 text-xs font-bold uppercase tracking-[0.2em] text-[#3646FF]">
              <Keyboard className="h-4 w-4" />
              Keyboard First
            </div>
            <h2 className="mt-2 text-3xl font-extrabold tracking-tight text-[#161822]">
              Navigate all 1,189 chapters without touching the mouse.
            </h2>
          </div>
        </div>

        <div className="mt-10 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
          {SHORTCUTS.map((s) => (
            <div
              key={s.key}
              className="flex flex-col justify-between rounded-xl border border-black/8 bg-white p-4 shadow-xs"
            >
              <kbd className="inline-block w-fit rounded-lg border border-black/15 bg-[#FAF6F0] px-2.5 py-1 font-mono text-xs font-bold text-[#161822]">
                {s.key}
              </kbd>
              <p className="mt-3 text-sm text-[#525866]">{s.desc}</p>
            </div>
          ))}
        </div>
      </section>

      {/* Install & Open Source Footer */}
      <section
        id="install"
        className="border-t border-black/8 bg-[#FAF6F0] py-20"
      >
        <div className="mx-auto max-w-[1120px] px-6 text-center">
          <h2 className="text-3xl font-extrabold tracking-tight text-[#161822]">
            Install Selah on your Omarchy PC
          </h2>
          <p className="mx-auto mt-3 max-w-xl text-sm text-[#525866]">
            100% open source under dual MIT / Apache-2.0 licenses. Zero
            telemetry, zero ads, forever free.
          </p>

          <div className="mt-8">
            <InstallTabs />
          </div>

          <footer className="mt-16 flex flex-col items-center justify-between gap-4 border-t border-black/8 pt-8 text-xs text-[#6B7280] sm:flex-row">
            <div className="flex items-center gap-2 font-semibold text-[#161822]">
              <SelahLogo className="h-5 w-5" />
              <span>Selah · Built in Rust for Omarchy Linux</span>
            </div>
            <div className="flex items-center gap-6">
              <span>MIT / Apache-2.0</span>
              <a
                href="https://platform.youversion.com"
                target="_blank"
                rel="noreferrer"
                className="hover:text-[#161822]"
              >
                YouVersion Platform
              </a>
              <a
                href="https://github.com/natnael-eyuel-dev/selah"
                target="_blank"
                rel="noreferrer"
                className="hover:text-[#161822]"
              >
                GitHub
              </a>
            </div>
          </footer>
        </div>
      </section>
    </div>
  );
}
