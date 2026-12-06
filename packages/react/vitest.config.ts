import { fileURLToPath } from 'node:url';
import { defaultClientConditions, defaultServerConditions } from 'vite';
import { defineConfig } from 'vitest/config';

// `@halogenhq/core` resolves to its sources, as in the panel's bundle, so that the tests run the workspace's core.
const source = '@halogenhq/source';

export default defineConfig({
    resolve: {
        alias: { '@': fileURLToPath(new URL('./src', import.meta.url)) },
        conditions: [source, ...defaultClientConditions],
    },
    ssr: { resolve: { conditions: [source, ...defaultServerConditions] } },
    test: { include: ['src/**/*.test.{ts,tsx}'], setupFiles: ['vitest.setup.ts'], environment: 'node' },
});
