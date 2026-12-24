import { fileURLToPath } from "node:url";
import { defineConfig } from "vite-plus";

export default defineConfig({
  publicDir: fileURLToPath(new URL("./tests/arcade-port/public", import.meta.url)),
  build: { assetsInlineLimit: 0 },
  server: {
    host: "127.0.0.1",
    port: 1420,
    strictPort: true,
    watch: {
      ignored: ["**/.atl/**", "**/src-tauri/target/**"],
    },
  },
});
