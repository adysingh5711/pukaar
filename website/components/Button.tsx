import Link from "next/link";

type Props = { href: string; children: React.ReactNode; solid?: boolean; className?: string; label?: string; newTab?: boolean };

// Pill link. Solid for the one main action per block, outline for the rest.
export function Button({ href, children, solid, className = "", label, newTab }: Props) {
  const external = href.startsWith("http");
  const cls = `label inline-flex min-h-11 items-center gap-2 rounded-full border px-5 py-3 transition duration-300 ease-[var(--ease)] hover:-translate-y-0.5 hover:border-signal hover:bg-signal hover:text-bg ${
    solid ? "border-ink bg-ink text-bg" : "border-line text-ink"
  } ${className}`;
  return external ? (
    <a href={href} className={cls} aria-label={label} {...(newTab && { target: "_blank", rel: "noopener noreferrer" })}>
      {children} <span aria-hidden>↗</span>
    </a>
  ) : (
    <Link href={href} className={cls} aria-label={label}>
      {children}
    </Link>
  );
}
