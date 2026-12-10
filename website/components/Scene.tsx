import Image from "next/image";
import type { ImageSlot } from "@/lib/content";

type Props = { img: ImageSlot; caption?: string; sizes?: string; className?: string };

// A scene photo in grayscale; colour returns on hover. The frame never grows
// past the photo's own pixel width.
export function Scene({ img, caption, sizes = "(min-width: 1024px) 50vw, 100vw", className = "" }: Props) {
  return (
    <figure className={`scene ${className}`}>
      <div className="overflow-hidden rounded-[18px] border border-line" style={{ maxWidth: img.w }}>
        <Image src={img.src} width={img.w} height={img.h} alt={img.alt} sizes={sizes} className="h-auto w-full" />
      </div>
      {caption && <figcaption className="mt-3 font-mono text-xs text-bronze">{caption}</figcaption>}
    </figure>
  );
}
