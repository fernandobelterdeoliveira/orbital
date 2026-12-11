import { defineConfig } from "vite";

const proxy = {
  "/api": process.env.ORBITAL_API_URL || "http://127.0.0.1:3080",
};

export default defineConfig({
  server: { proxy },
  preview: { proxy },
});
