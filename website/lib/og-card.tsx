import { ImageResponse } from "next/og";
import { site } from "./content";
import { logoDataUri } from "./og-logo";

export const cardSize = { width: 1200, height: 630 };

// The 1200x630 share card: dark ink, the bell, the liner. Orange only in the bell and one rule.
export async function card(headline: string = site.liner, subline?: string) {
  const logo = await logoDataUri();
  return new ImageResponse(
    (
      <div style={{ width: "100%", height: "100%", display: "flex", alignItems: "center", background: "#0a0c0b", color: "#ececE4", padding: "0 96px" }}>
        {/* eslint-disable-next-line @next/next/no-img-element */}
        <img src={logo} width={238} height={386} alt="" />
        <div style={{ display: "flex", flexDirection: "column", marginLeft: 88, flex: 1 }}>
          <div style={{ fontSize: 40, letterSpacing: 6, textTransform: "uppercase", color: "#a3a49c" }}>{site.name}</div>
          <div style={{ width: 96, height: 4, background: "#ff6700", margin: "28px 0 36px" }} />
          <div style={{ fontSize: headline.length > 48 ? 64 : 76, lineHeight: 1.08, letterSpacing: -1.5 }}>{headline}</div>
          {subline && <div style={{ fontSize: 34, lineHeight: 1.3, marginTop: 28, color: "#a3a49c" }}>{subline}</div>}
        </div>
      </div>
    ),
    cardSize,
  );
}
