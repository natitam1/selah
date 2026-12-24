import type { Metadata } from "next";
import { Bricolage_Grotesque, Instrument_Sans, Literata, JetBrains_Mono } from "next/font/google";
import "./globals.css";

const bricolage = Bricolage_Grotesque({
  subsets: ["latin"],
  variable: "--font-display",
  display: "swap",
});

const instrumentSans = Instrument_Sans({
  subsets: ["latin"],
  variable: "--font-sans",
  display: "swap",
});

const literata = Literata({
  subsets: ["latin"],
  variable: "--font-serif",
  display: "swap",
});

const jetbrainsMono = JetBrains_Mono({
  subsets: ["latin"],
  variable: "--font-mono",
  display: "swap",
});

export const metadata: Metadata = {
  title: "Selah — The Native Rust Bible App for Omarchy",
  description:
    "Blazing-fast, distraction-free, native Rust + GTK4 Bible reader built for Omarchy Linux. Live Omarchy theme sync, sub-2ms offline FTS5 search, and official YouVersion Platform API support.",
  icons: {
    icon: [
      { url: "/selah.svg", type: "image/svg+xml" },
      { url: "/favicon.ico", sizes: "16x16 32x32 48x48" },
    ],
    shortcut: "/favicon.ico",
  },
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en" className={`${bricolage.variable} ${instrumentSans.variable} ${literata.variable} ${jetbrainsMono.variable}`}>
      <body className="min-h-screen antialiased selection:bg-[#3646ff]/20 selection:text-[#161822]">
        {children}
      </body>
    </html>
  );
}
