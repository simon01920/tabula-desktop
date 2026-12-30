import adapter from "@sveltejs/adapter-static";
import { sveltekit } from "@sveltejs/kit/vite";
import { defineConfig } from "vite";

export default defineConfig({
  // SPA mode: no server rendering (see routes/+layout.ts), one fallback page.
  plugins: [sveltekit({ adapter: adapter({ fallback: "index.html" }) })],
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**"] },
  },
});
