import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  /* config options here */
  basePath: "/web",
  output: "export",
  trailingSlash: true,
  reactCompiler: true,
};

export default nextConfig;
