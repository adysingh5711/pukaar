import Image from "next/image";
import { shotSize } from "@/lib/shot-size";

type Props = { name: string; alt: string; sizes?: string; eager?: boolean; className?: string };

// An app screenshot in a hairline vitrine. Renders the light and dark file;
// CSS shows the one that matches the theme (see .shot-light in globals.css).
export function Shot({ name, alt, sizes = "(min-width: 1024px) 60vw, 100vw", eager, className = "" }: Props) {
  const props = { width: shotSize.w, height: shotSize.h, sizes, loading: eager ? ("eager" as const) : undefined };
  return (
    <figure className={`relative rounded-[18px] border border-line bg-bg-2 p-2 sm:p-3 ${className}`}>
      {["left-2 top-2", "right-2 top-2", "bottom-2 left-2", "bottom-2 right-2"].map((pos) => (
        <span key={pos} aria-hidden className={`absolute size-1 rounded-full bg-dim/60 ${pos}`} />
      ))}
      <Image {...props} alt={alt} src={`/shots/${name}.png`} className="shot-light h-auto w-full rounded-[10px]" />
      <Image {...props} alt={alt} src={`/shots/${name}-dark.png`} className="shot-dark h-auto w-full rounded-[10px]" />
    </figure>
  );
}
