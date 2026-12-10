import { ImageResponse } from "next/og";
import { logoDataUri } from "@/lib/og-logo";

export const size = { width: 180, height: 180 };
export const contentType = "image/png";

// The brand bell on the site's dark ink, for iOS home screens.
export default async function Icon() {
  const logo = await logoDataUri();
  return new ImageResponse(
    (
      <div style={{ width: "100%", height: "100%", display: "flex", alignItems: "center", justifyContent: "center", background: "#0a0c0b" }}>
        <img src={logo} width={80} height={130} alt="" />
      </div>
    ),
    size,
  );
}
