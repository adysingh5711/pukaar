// The site's public origin, for metadataBase and absolute links.
export const siteUrl = process.env.NEXT_PUBLIC_SITE_URL ?? "https://pukaar-logos.vercel.app";

// Optional Google ids. Nothing from Google loads unless one is set (see app/layout.tsx and .env.example).
export const gaId = process.env.NEXT_PUBLIC_GA_ID;
export const gtmId = process.env.NEXT_PUBLIC_GTM_ID ?? "GTM-MHXNKQ9D";
// True when any Google tag loads. The privacy page reads this.
export const googleOn = Boolean(gaId || gtmId);
