// The site's public origin, for metadataBase and absolute links.
export const siteUrl = process.env.NEXT_PUBLIC_SITE_URL ?? "https://pukaar-logos.vercel.app";

// Google Analytics 4 measurement id. Set NEXT_PUBLIC_GA_ID to override, or to an empty value to turn it off (see app/layout.tsx).
export const gaId = process.env.NEXT_PUBLIC_GA_ID ?? "G-CFDL5LY9ZF";

// Ahrefs Web Analytics public site key (not a secret). Set NEXT_PUBLIC_AHREFS_KEY to override, or to an empty value to turn it off (see app/layout.tsx).
export const ahrefsKey = process.env.NEXT_PUBLIC_AHREFS_KEY ?? "4eBMfEe3n3NNK+ZQRHLWWw";
