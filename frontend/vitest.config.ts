import { defineConfig, mergeConfig } from 'vitest/config';
import { quasarViteTestingConfig } from '@quasar/quasar-app-extension-testing-unit-vitest/config';

// The app's own Vite config (Quasar plugin, aliases, defineEnv), minus the dev-server-only plugins:
// tests run against exactly what "quasar dev" and "quasar build" compile.
// https://vitest.dev/config/
export default defineConfig(async () =>
  mergeConfig(await quasarViteTestingConfig(), {
    test: {
      environment: 'happy-dom',
      setupFiles: ['test/setup.ts'],
      // Tests live next to the code they cover.
      include: ['src/**/*.test.ts'],
    },
  }),
);
