import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { defaultClientConditions, defaultServerConditions } from 'vite';
import { defineConfig } from 'vitest/config';

// `@halogenhq/core` resolves to its sources, as in the panel's bundle, so that the tests run the workspace's core.
const source = '@halogenhq/source';

// The theme's breakpoints, which core's preset emits in the panel's stylesheet and which a component that switches with
// the window reads; jsdom loads no stylesheet, so the setup gives the document these.
const preset = readFileSync(new URL('../core/css/preset.css', import.meta.url), 'utf8');
const breakpoints = (preset.match(/--breakpoint-[\w-]+:[^;]+;/g) ?? []).join(' ');

declare module 'vitest' {
    export interface ProvidedContext {
        breakpoints: string;
    }
}

export default defineConfig({
    resolve: {
        alias: [
            { find: '@', replacement: fileURLToPath(new URL('./src', import.meta.url)) },
            // The registry's components import the package's `cn`, and take the panel's.
            { find: /^cn$/, replacement: fileURLToPath(new URL('./src/lib/cn.ts', import.meta.url)) },
        ],
        conditions: [source, ...defaultClientConditions],
    },
    ssr: { resolve: { conditions: [source, ...defaultServerConditions] } },
    test: {
        include: ['src/**/*.test.{ts,tsx}'],
        setupFiles: ['vitest.setup.ts'],
        environment: 'node',
        // Event Calendar runs on Svelte, of which Node on its own takes the server's build.
        server: { deps: { inline: ['@event-calendar/core', 'svelte', 'esm-env'] } },
        // Past the setup's `asyncUtilTimeout`, so that a query that waits for a chunk fails by its own message.
        testTimeout: 15_000,
        provide: { breakpoints },
    },
});
