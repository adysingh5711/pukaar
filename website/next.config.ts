import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  /* config options here */
  cacheComponents: true,
  partialPrefetching: true,
  // Modern formats. 75 is the default quality; 85 is used by the install screenshots (components/install/ShotLink.tsx).
  images: { formats: ["image/avif", "image/webp"], qualities: [75, 85] },
  turbopack: {
    rules: {
      "*.css": {
        loaders: ["@tailwindcss/turbopack"],
        as: "*.css",
      },
    },
  },
};

export default nextConfig;
