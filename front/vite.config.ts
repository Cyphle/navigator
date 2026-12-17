import path from "node:path";
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig, loadEnv } from "vite";
import { stripApiPrefix } from "./src/lib/proxy.ts";

export default defineConfig(({ mode }) => {
  const env = loadEnv(mode, process.cwd(), "");
  const gateway = env.GATEWAY_URL || "http://127.0.0.1:8080";
  return {
    plugins: [react(), tailwindcss()],
    resolve: { alias: { "@": path.resolve(import.meta.dirname, "src") } },
    server: {
      host: "127.0.0.1",
      port: 5173,
      strictPort: true,
      // The front only talks to /api; the gateway receives the path without the prefix.
      proxy: {
        // A key starting with ^ is a RegExp: only /api, /api/... and /api?... are proxied.
        "^/api(/|\\?|$)": {
          target: gateway,
          changeOrigin: true,
          rewrite: stripApiPrefix,
        },
      },
    },
    test: {
      environment: "jsdom",
      setupFiles: ["./src/test/setup.ts"],
    },
  };
});
