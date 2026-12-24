// Builds Svelte's asset module as `vite.halogen.config.ts` builds React's, into a directory of its own.
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';

export default defineConfig({
    plugins: [svelte()],
    publicDir: false,
    build: {
        outDir: 'public/build/svelte/halogen-extensions',
        emptyOutDir: true,
        manifest: 'manifest.json',
        lib: {
            entry: 'resources/svelte/halogen-extensions.ts',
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
