import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

// Tauri 讀取 build.outDir（tauri.conf.json 的 frontendDist=../dist）作為 release 前端資產；
// dev 模式由下方 server 供應（devUrl 指向同一個埠）。Desktop 用 1420，兩個 app 可以同時開發。
export default defineConfig({
  plugins: [react(), tailwindcss()],
  base: "./",
  server: { port: 1430, strictPort: true },
  build: { outDir: "dist", emptyOutDir: true },
});
