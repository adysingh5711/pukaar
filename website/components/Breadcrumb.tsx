import Link from "next/link";

// Visible "Home / label" trail. Matches the BreadcrumbList that lib/seo.ts writes for the same page.
export function Breadcrumb({ label }: { label: string }) {
  return (
    <nav aria-label="Breadcrumb" className="load mb-6 font-mono text-xs text-bronze" style={{ "--i": 0 } as React.CSSProperties}>
      <ol className="flex gap-2">
        <li>
          <Link href="/" className="underline-offset-4 hover:text-signal hover:underline">Home</Link>
        </li>
        <li aria-hidden>/</li>
        <li aria-current="page">{label}</li>
      </ol>
    </nav>
  );
}
