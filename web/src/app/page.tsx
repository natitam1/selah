import { Github, Search, Terminal, KeyRound, Palette } from "lucide-react";
import { SelahAppShowcase } from "@/components/SelahAppShowcase";
import { IllustrationStack } from "@/components/IllustrationStack";
import { InstallTabs } from "@/components/InstallTabs";
import { SelahLogo } from "@/components/SelahLogo";

const SHORTCUTS = [
  { key: "Ctrl + K", label: "Jump to passage" },
  { key: "/", label: "Full-text search" },
  { key: "[  /  ]", label: "Previous or next chapter" },
  { key: "j  /  k", label: "Scroll down or up" },
  { key: "z", label: "Zen focus mode" },
  { key: "Ctrl + B", label: "Toggle book sidebar" },
  { key: "Ctrl + / -", label: "Scale reading text" },
  { key: "?", label: "Shortcuts reference" },
];

export default function HomePage() {
  return (
    <div className="min-h-screen w-full overflow-x-hidden bg-white text-[#11131b]">
      {/* Full-bleed creative Cobalt Hero (zero white left/right borders, minimal logo navbar, no quotes, rounded-full CTAs) */}
      <section className="hero-cobalt relative w-full pb-16 text-white sm:pb-24">
        <header className="mx-auto flex w-full max-w-[1180px] items-center justify-between px-6 py-5 sm:px-10">
          <a
            href="#"
            className="inline-flex items-center gap-2.5 text-sm font-medium tracking-tight text-white"
          >
            <span className="flex h-8 w-8 items-center justify-center rounded-full bg-white shadow-sm">
              <SelahLogo className="h-5 w-5" />
            </span>
            <span>Selah</span>
          </a>

          <a
            href="#install"
            className="rounded-full bg-white px-5 py-2 text-xs font-medium text-[#1b2478] transition-colors duration-150 hover:bg-white/90"
          >
            Install
          </a>
        </header>

        <div className="mx-auto mt-10 max-w-[780px] px-6 text-center sm:mt-14">
          <h1 className="mx-auto max-w-[660px] text-[36px] font-medium leading-[1.08] tracking-[-0.03em] text-white sm:text-[54px] md:text-[60px]">
            Selah is the Bible app Omarchy has been waiting for
          </h1>

          <p className="mx-auto mt-5 max-w-[500px] text-[15px] leading-relaxed text-white/82 sm:text-base">
            A fast, quiet native Rust reader for Wayland with offline search,
            live desktop themes, and YouVersion API support.
          </p>

          <div className="mt-8 flex flex-wrap items-center justify-center gap-3">
            <a
              href="#install"
              className="inline-flex items-center gap-2 rounded-full bg-white px-6 py-3 text-sm font-medium text-[#192064] shadow-sm transition-colors duration-150 hover:bg-white/92"
            >
              <Terminal className="h-4 w-4 text-[#3142FF]" strokeWidth={1.75} />
              Install for Omarchy
            </a>

            <a
              href="https://github.com/natnael-eyuel-dev/selah"
              target="_blank"
              rel="noreferrer"
              className="inline-flex items-center gap-2 rounded-full bg-[#1e2ab8] px-6 py-3 text-sm font-medium text-white ring-1 ring-white/20 transition-colors duration-150 hover:bg-[#17229e]"
            >
              <Github className="h-4 w-4" strokeWidth={1.75} />
              GitHub
            </a>
          </div>
        </div>

        <div className="mt-12 sm:mt-16">
          <SelahAppShowcase />
        </div>
      </section>

      {/* BibleProject-inspired calm illustration stack section */}
      <section className="w-full bg-[#f5f7fb] py-20 sm:py-28">
        <div className="mx-auto max-w-[1040px] px-6 text-center">
          <h2 className="text-[30px] font-medium tracking-[-0.025em] text-[#11131b] sm:text-[42px]">
            A quiet place for daily Scripture
          </h2>
          <p className="mx-auto mt-3 max-w-[500px] text-base leading-relaxed text-[#525866]">
            Hover over the stack to explore. No feeds, no streaks, and no
            Chromium memory overhead.
          </p>

          <div className="mt-10">
            <IllustrationStack />
          </div>
        </div>
      </section>

      {/* OpenAI Codex-inspired alternating visual feature rows */}
      <section className="mx-auto w-full max-w-[1140px] space-y-24 px-6 py-24 sm:space-y-32 sm:py-32">
        {/* Row 1: Text Left, Soft Periwinkle Search Card Right */}
        <div className="grid items-center gap-10 lg:grid-cols-[0.82fr_1.18fr] lg:gap-16">
          <div className="max-w-[380px]">
            <h2 className="text-[28px] font-medium leading-[1.15] tracking-[-0.02em] text-[#11131b] sm:text-[34px]">
              Find any verse before you finish typing
            </h2>
            <p className="mt-4 text-[15px] leading-relaxed text-[#525866]">
              Selah bundles the complete 66-book public-domain Berean Standard
              Bible indexed in SQLite FTS5. All 31,086 verses stay searchable
              offline in under 2 milliseconds.
            </p>
          </div>

          <div className="codex-frame overflow-hidden rounded-[22px] p-6 sm:p-10">
            <div className="relative mx-auto max-w-[480px]">
              <div className="rounded-2xl bg-white/75 p-5 shadow-sm ring-1 ring-white/60 backdrop-blur-sm">
                <div className="flex items-center gap-2.5 rounded-full bg-white px-4 py-2.5 text-sm text-[#11131b] shadow-xs">
                  <Search className="h-4 w-4 text-[#727988]" strokeWidth={1.75} />
                  <span>shepherd</span>
                </div>
                <div className="mt-4 space-y-2.5 opacity-60">
                  <div className="h-2.5 w-3/4 rounded-full bg-[#11131b]/10" />
                  <div className="h-2.5 w-5/6 rounded-full bg-[#11131b]/10" />
                  <div className="h-2.5 w-2/3 rounded-full bg-[#11131b]/10" />
                </div>
              </div>

              <div className="codex-float relative -mt-12 ml-auto w-[92%] rounded-2xl bg-white p-5 shadow-[0_24px_50px_-16px_rgba(30,42,184,0.28)] ring-1 ring-black/6 transition-transform duration-200 hover:-translate-y-1">
                <div className="flex items-center justify-between text-xs text-[#727988]">
                  <span className="font-medium text-[#11131b]">31,086 verses indexed</span>
                  <span className="font-mono tabular-nums">0.4 ms</span>
                </div>
                <div className="mt-3 divide-y divide-black/6 text-xs">
                  <div className="py-2.5">
                    <div className="font-medium text-[#11131b]">Psalm 23:1</div>
                    <div className="mt-0.5 text-[#525866]">
                      The LORD is my shepherd; I shall not want.
                    </div>
                  </div>
                  <div className="py-2.5">
                    <div className="font-medium text-[#11131b]">John 10:11</div>
                    <div className="mt-0.5 text-[#525866]">
                      I am the good shepherd. The good shepherd lays down His life for the sheep.
                    </div>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>

        {/* Row 2: Visual Left, Text Right */}
        <div className="grid items-center gap-10 lg:grid-cols-[1.18fr_0.82fr] lg:gap-16">
          <div className="codex-frame-alt order-2 overflow-hidden rounded-[22px] p-6 sm:p-10 lg:order-1">
            <div className="mx-auto max-w-[460px] rounded-2xl bg-white p-6 shadow-[0_24px_50px_-16px_rgba(30,42,184,0.25)] ring-1 ring-black/6">
              <div className="flex items-center gap-2 text-sm font-medium text-[#11131b]">
                <Palette className="h-4 w-4 text-[#3142FF]" strokeWidth={1.75} />
                <span>Live desktop sync</span>
              </div>
              <div className="mt-4 space-y-2.5 font-mono text-xs">
                {[
                  { file: "colors.toml", value: "Rosé Pine Dawn", swatch: "#56949f" },
                  { file: "socket2.sock", value: "rounding: 0px", swatch: "#3142ff" },
                  { file: "shell.toml", value: "base-size: 10px", swatch: "#ff8b84" },
                ].map((item) => (
                  <div
                    key={item.file}
                    className="flex items-center justify-between rounded-xl bg-[#f5f7fb] px-3.5 py-2.5"
                  >
                    <span className="text-[#525866]">{item.file}</span>
                    <span className="inline-flex items-center gap-2 font-sans font-medium text-[#11131b]">
                      <span
                        className="h-2.5 w-2.5 rounded-full"
                        style={{ backgroundColor: item.swatch }}
                      />
                      {item.value}
                    </span>
                  </div>
                ))}
              </div>
            </div>
          </div>

          <div className="order-1 max-w-[380px] lg:order-2">
            <h2 className="text-[28px] font-medium leading-[1.15] tracking-[-0.02em] text-[#11131b] sm:text-[34px]">
              Matches your Omarchy theme live
            </h2>
            <p className="mt-4 text-[15px] leading-relaxed text-[#525866]">
              Selah listens for file updates and Hyprland config reloads with
              zero polling. Switch themes, text size, or corner rounding and
              every control adapts right away.
            </p>
          </div>
        </div>

        {/* Row 3: Text Left, YouVersion & Keyring Visual Right */}
        <div className="grid items-center gap-10 lg:grid-cols-[0.82fr_1.18fr] lg:gap-16">
          <div className="max-w-[380px]">
            <h2 className="text-[28px] font-medium leading-[1.15] tracking-[-0.02em] text-[#11131b] sm:text-[34px]">
              Offline first, YouVersion when connected
            </h2>
            <p className="mt-4 text-[15px] leading-relaxed text-[#525866]">
              Read BSB with zero setup or connect a free App Key from{" "}
              <a
                href="https://platform.youversion.com"
                target="_blank"
                rel="noreferrer"
                className="text-[#3142FF] underline underline-offset-2"
              >
                platform.youversion.com
              </a>
              . Keys live in your Linux Secret Service keyring, never in plain
              config files.
            </p>
          </div>

          <div className="codex-frame overflow-hidden rounded-[22px] p-6 sm:p-10">
            <div className="mx-auto max-w-[440px] space-y-3">
              <div className="flex items-center justify-between rounded-2xl bg-white p-4 shadow-sm ring-1 ring-black/6">
                <div>
                  <div className="text-sm font-medium text-[#11131b]">
                    Berean Standard Bible
                  </div>
                  <div className="text-xs text-[#727988]">
                    Bundled offline SQLite FTS5
                  </div>
                </div>
                <span className="rounded-full bg-[#f5f7fb] px-3 py-1 font-mono text-xs text-[#11131b]">
                  BSB
                </span>
              </div>

              <div className="flex items-center justify-between rounded-2xl bg-white p-4 shadow-sm ring-1 ring-black/6">
                <div>
                  <div className="text-sm font-medium text-[#11131b]">
                    YouVersion Platform API
                  </div>
                  <div className="text-xs text-[#727988]">
                    Respects Cache-Control and attribution
                  </div>
                </div>
                <span className="rounded-full bg-[#3142FF]/10 px-3 py-1 font-mono text-xs text-[#3142FF]">
                  v1
                </span>
              </div>

              <div className="flex items-center gap-2.5 rounded-2xl bg-[#121520] px-4 py-3 text-xs text-white/90 shadow-sm">
                <KeyRound className="h-4 w-4 text-[#8FA2FF]" strokeWidth={1.75} />
                <span className="font-mono">Stored in Linux Secret Service (oo7)</span>
              </div>
            </div>
          </div>
        </div>

        {/* Row 4: Headless CLI Visual Left, Text Right */}
        <div className="grid items-center gap-10 lg:grid-cols-[1.18fr_0.82fr] lg:gap-16">
          <div className="codex-frame-alt order-2 overflow-hidden rounded-[22px] p-6 sm:p-10 lg:order-1">
            <div className="mx-auto max-w-[460px] rounded-2xl bg-[#121520] p-5 font-mono text-xs leading-relaxed text-white/88 shadow-[0_24px_50px_-16px_rgba(17,19,27,0.4)]">
              <div className="text-[#8FA2FF]">$ selah passage &quot;John 3:16&quot; --json</div>
              <pre className="mt-3 overflow-x-auto text-[11.5px] text-white/78">
{`{
  "reference": "John 3:16",
  "translation": "BSB",
  "usfm": "JHN.3.16"
}`}
              </pre>
            </div>
          </div>

          <div className="order-1 max-w-[380px] lg:order-2">
            <h2 className="text-[28px] font-medium leading-[1.15] tracking-[-0.02em] text-[#11131b] sm:text-[34px]">
              Scripture in your terminal and scripts
            </h2>
            <p className="mt-4 text-[15px] leading-relaxed text-[#525866]">
              Every lookup, full-text search, and Verse of the Day works without
              a display and emits structured JSON for pipelines and agents.
            </p>
          </div>
        </div>
      </section>

      {/* Quiet hairline Keyboard Shortcuts index */}
      <section className="w-full border-t border-black/8 bg-[#f5f7fb] py-20">
        <div className="mx-auto max-w-[1040px] px-6">
          <h2 className="text-[26px] font-medium tracking-[-0.02em] text-[#11131b] sm:text-[32px]">
            Keyboard shortcuts
          </h2>
          <div className="mt-8 grid gap-x-10 gap-y-0 border-t border-black/8 sm:grid-cols-2">
            {SHORTCUTS.map((s) => (
              <div
                key={s.key}
                className="flex items-center justify-between border-b border-black/8 py-3.5 text-sm"
              >
                <span className="text-[#525866]">{s.label}</span>
                <kbd className="rounded-lg border border-black/12 bg-white px-2.5 py-1 font-mono text-xs font-medium text-[#11131b]">
                  {s.key}
                </kbd>
              </div>
            ))}
          </div>
        </div>
      </section>

      {/* Install & Minimal Footer */}
      <section id="install" className="w-full border-t border-black/8 bg-white py-20 sm:py-24">
        <div className="mx-auto max-w-[1040px] px-6 text-center">
          <h2 className="text-[28px] font-medium tracking-[-0.02em] text-[#11131b] sm:text-[36px]">
            Install Selah on Omarchy
          </h2>
          <p className="mx-auto mt-3 max-w-md text-sm text-[#525866]">
            Open source under MIT and Apache-2.0. Free with zero telemetry.
          </p>

          <div className="mt-8">
            <InstallTabs />
          </div>

          <footer className="mt-20 flex flex-col items-center justify-between gap-4 border-t border-black/8 pt-8 text-xs text-[#727988] sm:flex-row">
            <div className="inline-flex items-center gap-2 font-medium text-[#11131b]">
              <SelahLogo className="h-5 w-5" />
              <span>Selah</span>
            </div>
            <div className="flex flex-wrap items-center justify-center gap-6">
              <span>MIT / Apache-2.0</span>
              <a
                href="https://platform.youversion.com"
                target="_blank"
                rel="noreferrer"
                className="transition-colors hover:text-[#11131b]"
              >
                YouVersion Platform
              </a>
              <a
                href="https://github.com/natnael-eyuel-dev/selah"
                target="_blank"
                rel="noreferrer"
                className="transition-colors hover:text-[#11131b]"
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
