"use client";

import Image from "next/image";
import { useRef, useState } from "react";
import type { InstallImage } from "@/lib/install";

// Vitrine frame around a screenshot. A click opens the full-resolution file in a native <dialog>.
// Without JavaScript the link opens the image file itself.
export function ShotLink({ image, sizes, eager }: { image: InstallImage; sizes: string; eager?: boolean }) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [open, setOpen] = useState(false);
  const { src, alt, w, h } = image;
  return (
    <figure className="relative rounded-[18px] border border-line bg-bg-2 p-2 sm:p-3">
      {["left-2 top-2", "right-2 top-2", "bottom-2 left-2", "bottom-2 right-2"].map((pos) => (
        <span key={pos} aria-hidden className={`absolute z-10 size-1 rounded-full bg-dim/60 ${pos}`} />
      ))}
      <a
        href={src}
        className="group relative block overflow-hidden rounded-[10px]"
        onClick={(e) => {
          e.preventDefault();
          setOpen(true);
          dialog.current?.showModal();
        }}
      >
        <Image src={src} alt={alt} width={w} height={h} sizes={sizes} quality={85} loading={eager ? "eager" : "lazy"} className="h-auto w-full" />
        <span className="label absolute right-3 bottom-3 rounded-full bg-bg/85 px-3 py-1.5 text-ink opacity-0 backdrop-blur transition-opacity duration-300 group-hover:opacity-100 group-focus-visible:opacity-100 max-md:opacity-100">
          Enlarge<span className="sr-only"> screenshot</span>
        </span>
      </a>
      <dialog
        ref={dialog}
        aria-label={alt}
        onClose={() => setOpen(false)}
        onClick={(e) => e.target === dialog.current && dialog.current?.close()}
        className="m-auto max-h-[94dvh] w-fit max-w-[96vw] rounded-[18px] border border-line bg-bg-2 p-2 text-ink backdrop:bg-black/80 sm:p-3"
      >
        <div className="flex items-start justify-between gap-4 pb-3">
          <p className="max-w-3xl text-sm leading-relaxed text-dim">{alt}</p>
          <button
            type="button"
            autoFocus
            onClick={() => dialog.current?.close()}
            className="label shrink-0 rounded-full border border-line px-4 py-2 transition-colors hover:border-signal hover:bg-signal hover:text-bg"
          >
            Close
          </button>
        </div>
        {/* The original file at full size: unoptimized, and only rendered while the dialog is open. */}
        {open && <Image src={src} alt={alt} width={w} height={h} unoptimized className="h-auto max-h-[78dvh] w-auto max-w-full rounded-[10px]" />}
      </dialog>
    </figure>
  );
}
