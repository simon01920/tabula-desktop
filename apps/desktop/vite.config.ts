import adapter from "@sveltejs/adapter-static";
import { sveltekit } from "@sveltejs/kit/vite";
import { defineConfig, type Plugin } from "vite";

/** KaTeX also names its fonts for browsers that no web view here is. */
const woff2Only: Plugin = { name: "woff2-only", enforce: "pre", transform: (code, id) => (/katex[^/]*\.css/.test(id) ? code.replace(/,url\([^)]+\.(?:woff|ttf)\) format\("\w+"\)/g, "") : undefined) };

export default defineConfig({
  // SPA mode: no server rendering (see routes/+layout.ts), one fallback page.
  plugins: [woff2Only, sveltekit({ adapter: adapter({ fallback: "index.html" }) })],
  clearScreen: false,
  // KaTeX's smallest fonts would become data: addresses, which the CSP refuses.
  build: { assetsInlineLimit: (file) => (file.includes("KaTeX_") ? false : undefined) },
  server: {
    port: 5173,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**"] },
  },
});
