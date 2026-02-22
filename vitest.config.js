import { defineConfig } from "vitest/config";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { svelteTesting } from "@testing-library/svelte/vite";
import path from "path";

export default defineConfig({
  plugins: [svelte({ hot: !process.env.VITEST }), svelteTesting()],
  test: {
    environment: "jsdom",
    globals: true,
    setupFiles: ["./tests/unit/setup.ts"],
    alias: {
      $lib: path.resolve(__dirname, "./src/lib"),
      $stores: path.resolve(__dirname, "./src/lib/stores"),
      $components: path.resolve(
        __dirname,
        "./src/lib/components/data-visualization",
      ),
      $app: path.resolve(
        __dirname,
        "./node_modules/@sveltejs/kit/src/runtime/app",
      ),
    },
    include: [
      "src/**/*.{test,spec}.{js,ts}",
      "tests/unit/**/*.{test,spec}.{js,ts}",
    ],
  },
  resolve: {
    alias: {
      $lib: path.resolve(__dirname, "./src/lib"),
    },
  },
});
