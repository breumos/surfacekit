import node from "@astrojs/node";
import { defineConfig } from "astro/config";

export default defineConfig({
  output: "server",
  adapter: node({ mode: "standalone" }),
  // The stylesheet and the copy button come from the `site` crate, so the examples look alike.
  vite: { server: { fs: { allow: ["../.."] } } },
});
