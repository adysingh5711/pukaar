import { site } from "@/lib/content";
import { card } from "@/lib/og-card";

// The share card line. The site liner in lib/content.ts still says "a community".
const headline = "Where the community speaks up and follows through.";
export const alt = `${site.name}. ${headline}`;
export const size = { width: 1200, height: 630 };
export const contentType = "image/png";

export default function Image() {
  return card(headline);
}
