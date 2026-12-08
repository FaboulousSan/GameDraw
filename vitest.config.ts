import { configDefaults, defineConfig } from "vitest/config";

// Vitest et node:test sont deux moteurs distincts. Les deux suites CLI
// sont exécutées par npm run test:node (et par DEV-AUTO), pas par Vitest.
export default defineConfig({
  test: {
    environment: "node",
    exclude: [
      ...configDefaults.exclude,
      "tools/collect-windows-release.test.mjs",
      "tools/verify-cover-persistence.test.mjs",
    ],
  },
});
