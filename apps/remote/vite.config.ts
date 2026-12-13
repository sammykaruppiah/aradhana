import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

/**
 * The phone remote (`index.html`) and the stream page for OBS and vMix
 * (`stream.html`) are built into `dist/` and served by Aradhana itself
 * (see `crates/sw-server`). While developing, `pnpm dev` here serves it on
 * port 1430 and passes the server's routes on to a running Aradhana
 * with the remote turned on.
 */
const simpleworship = "http://127.0.0.1:7270";

export default defineConfig({
  plugins: [svelte()],
  // Served from the root of Aradhana's server.
  base: "/",
  server: {
    port: 1430,
    host: true,
    proxy: {
      "/api": simpleworship,
      "/media": simpleworship,
      "/thumbnails": simpleworship,
      "/ws": { target: simpleworship.replace("http", "ws"), ws: true },
    },
  },
  build: {
    // Phones from the last few years: iOS 15+ Safari, Android Chrome (and
    // the Chromium inside OBS and vMix).
    target: ["es2022", "safari15", "chrome100"],
    rollupOptions: {
      input: { remote: "index.html", stream: "stream.html" },
    },
  },
});
