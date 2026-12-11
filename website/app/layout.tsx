import type { Metadata, Viewport } from "next";
import { Instrument_Serif, Public_Sans, Fira_Code } from "next/font/google";
import { ViewTransition } from "react";
import { Analytics } from "@vercel/analytics/next";
import { SpeedInsights } from "@vercel/speed-insights/next";
import { GoogleAnalytics, GoogleTagManager } from "@next/third-parties/google";
import { Header } from "@/components/Header";
import { Footer } from "@/components/Footer";
import { JsonLd } from "@/components/JsonLd";
import { site } from "@/lib/content";
import { siteGraph } from "@/lib/seo";
import { gaId, gtmId, siteUrl } from "@/lib/site-url";
import "./globals.css";

const serif = Instrument_Serif({ variable: "--font-instrument", weight: "400", style: ["normal", "italic"], subsets: ["latin"] });
const sans = Public_Sans({ variable: "--font-public", subsets: ["latin"] });
const mono = Fira_Code({ variable: "--font-fira", subsets: ["latin"] });

// Search engine ownership tags, each rendered only when its env var is set (see .env.example).
const google = process.env.GOOGLE_SITE_VERIFICATION;
const bing = process.env.BING_SITE_VERIFICATION;

export const metadata: Metadata = {
  metadataBase: new URL(siteUrl),
  applicationName: site.name,
  title: site.title,
  description: site.description,
  ...((google || bing) && {
    verification: { ...(google && { google }), ...(bing && { other: { "msvalidate.01": bing } }) },
  }),
};

export const viewport: Viewport = {
  themeColor: [
    { media: "(prefers-color-scheme: light)", color: "#eeeeea" },
    { media: "(prefers-color-scheme: dark)", color: "#0a0c0b" },
  ],
};

export default function RootLayout({ children }: LayoutProps<"/">) {
  return (
    <html lang="en" className={`${serif.variable} ${sans.variable} ${mono.variable}`}>
      <body className="min-h-dvh">
        <JsonLd data={siteGraph} />
        <noscript>
          <style>{`.reveal{opacity:1;transform:none}`}</style>
        </noscript>
        <a href="#main" className="label sr-only focus:not-sr-only focus:fixed focus:left-4 focus:top-4 focus:z-[70] focus:bg-ink focus:px-4 focus:py-3 focus:text-bg">
          Skip to content
        </a>
        <Header />
        <ViewTransition>
          <main id="main">{children}</main>
        </ViewTransition>
        <Footer />
        {/* Cookieless Vercel tools. No-ops outside Vercel. */}
        <Analytics />
        <SpeedInsights />
        {/* Google loads only when an id is set. GA4 first. GTM is optional: if you use it, put the GA4 tag inside GTM and leave NEXT_PUBLIC_GA_ID unset so one measurement id is never counted twice. */}
        {gtmId && <GoogleTagManager gtmId={gtmId} />}
        {gaId && <GoogleAnalytics gaId={gaId} />}
      </body>
    </html>
  );
}
