// Builds Svelte's asset module as `react/vite.config.ts` builds React's, into a directory of its own.
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';

export default defineConfig({
    plugins: [svelte()],
    build: {
        outDir: 'dist/svelte/halogen-extensions',
        emptyOutDir: true,
        manifest: 'manifest.json',
        lib: {
            entry: 'svelte/halogen-extensions.ts',
            formats: ['es'],
            fileName: () => 'extensions.js',
        },
        rolldownOptions: {
            external: [
                '@halogenhq/core',
                '@halogenhq/core/registry',
                '@inertiajs/core',
                '@tiptap/core',
                /^svelte(\/|$)/,
                '@inertiajs/svelte',
                '@halogenhq/svelte',
                /^@ui-sdk\//,
            ],
        },
    },
});
