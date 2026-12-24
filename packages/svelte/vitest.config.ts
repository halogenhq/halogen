import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { svelteTesting } from '@testing-library/svelte/vite';
import { defaultClientConditions, defaultServerConditions } from 'vite';
import { defineConfig } from 'vitest/config';
import { lucideIcons } from './lucide.config.ts';

// `@halogenhq/core` resolves to its sources, so that the tests run the workspace's core.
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
    plugins: [svelte(), svelteTesting({ autoCleanup: false })],
    resolve: {
        alias: { '@': fileURLToPath(new URL('./src', import.meta.url)), lucide: lucideIcons },
        conditions: [source, ...defaultClientConditions],
    },
    ssr: { resolve: { conditions: [source, ...defaultServerConditions] } },
    test: {
        include: ['src/**/*.test.ts'],
        setupFiles: ['vitest.setup.ts'],
        environment: 'node',
        provide: { breakpoints },
    },
});
