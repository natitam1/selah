"use client";

import Image from "next/image";
import { SelahLogo } from "@/components/SelahLogo";

export function IllustrationStack() {
  return (
    <div className="group mx-auto flex max-w-[780px] flex-col items-center justify-center py-6 sm:py-10">
      {/* Desktop: BibleProject-inspired fanned 3-card stack with smooth hover spread */}
      <div className="relative hidden h-[300px] w-full max-w-[660px] items-center justify-center sm:flex">
        {/* Left card: Scholar scroll illustration */}
        <div
          className="fan-card absolute left-[46px] top-[26px] z-10 h-[236px] w-[236px] overflow-hidden rounded-[22px] bg-[#3d2027] shadow-[0_20px_50px_-16px_rgba(17,19,27,0.32)] ring-1 ring-black/10 transition-[transform,box-shadow] duration-300 ease-out [transform:rotate(-8deg)] group-hover:[transform:translate(-26px,-10px)_rotate(-11deg)] hover:!z-30 hover:![transform:translate(-30px,-22px)_rotate(-3deg)_scale(1.04)] hover:shadow-[0_30px_60px_-18px_rgba(17,19,27,0.42)]"
        >
          <Image
            src="/illustrations/scroll.webp"
            alt="Ancient scholar reading a parchment scroll in warm sunlight"
            fill
            sizes="236px"
            className="object-cover"
          />
        </div>

        {/* Center card: Morning reading sanctuary */}
        <div
          className="fan-card relative z-20 h-[252px] w-[252px] overflow-hidden rounded-[24px] bg-[#d9dcf0] shadow-[0_24px_60px_-18px_rgba(17,19,27,0.3)] ring-1 ring-white/80 transition-[transform,box-shadow] duration-300 ease-out group-hover:[transform:translateY(-14px)_scale(1.02)] hover:!z-30 hover:![transform:translateY(-24px)_scale(1.05)] hover:shadow-[0_32px_70px_-18px_rgba(17,19,27,0.4)]"
        >
          <Image
            src="/illustrations/sanctuary.webp"
            alt="Person reading an open Bible in a quiet sunlit room"
            fill
            sizes="252px"
            className="object-cover"
          />
        </div>

        {/* Right card: Selah collector linen cover edition */}
        <div
          className="fan-card absolute right-[46px] top-[26px] z-10 flex h-[236px] w-[236px] flex-col items-center justify-center overflow-hidden rounded-[22px] bg-[#0e1528] p-6 text-white shadow-[0_20px_50px_-16px_rgba(17,19,27,0.36)] ring-1 ring-white/15 transition-[transform,box-shadow] duration-300 ease-out [transform:rotate(8deg)] group-hover:[transform:translate(26px,-10px)_rotate(11deg)] hover:!z-30 hover:![transform:translate(30px,-22px)_rotate(3deg)_scale(1.04)] hover:shadow-[0_30px_60px_-18px_rgba(17,19,27,0.45)]"
        >
          <div className="flex h-full w-full flex-col items-center justify-center rounded-[14px] border border-white/12 bg-[radial-gradient(circle_at_50%_38%,rgba(54,70,255,0.28),transparent_68%)]">
            <SelahLogo variant="inverted" className="h-20 w-20" />
            <span className="mt-4 font-serif-scripture text-sm font-medium tracking-wide text-white/85">
              Selah
            </span>
          </div>
        </div>
      </div>

      {/* Mobile: clean 2-up + centered layout with zero horizontal overflow */}
      <div className="grid w-full max-w-[360px] grid-cols-2 gap-3 px-2 sm:hidden">
        <div className="relative aspect-square overflow-hidden rounded-2xl shadow-md ring-1 ring-black/10">
          <Image
            src="/illustrations/scroll.webp"
            alt="Ancient scholar reading a parchment scroll in warm sunlight"
            fill
            sizes="180px"
            className="object-cover"
          />
        </div>
        <div className="relative aspect-square overflow-hidden rounded-2xl shadow-md ring-1 ring-black/10">
          <Image
            src="/illustrations/sanctuary.webp"
            alt="Person reading an open Bible in a quiet sunlit room"
            fill
            sizes="180px"
            className="object-cover"
          />
        </div>
      </div>
    </div>
  );
}
