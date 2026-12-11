import tailwindcss from "@tailwindcss/vite";
import { defineConfig, loadEnv } from "vite";
import solid from "vite-plugin-solid";

export default defineConfig(({ mode }) => {
  const env = loadEnv(mode, ".", "");
  const base = env.VITE_APP_BASE || "/";
  return {
    base,
    publicDir: "../public",
    plugins: [solid(), tailwindcss()],
    worker: {
      format: "es",
    },
    envPrefix: [
      "ASSETS_MANAGER_OPTIONS",
      "DATA_CODE_ANALYZER_RESULT_ENDPOINT",
    ],
    server: {
      fs: {
        allow: [".."],
      },
    },
  };
});
