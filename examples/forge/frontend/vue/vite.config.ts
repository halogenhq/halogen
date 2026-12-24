// Builds Vue's asset module as `react/vite.config.ts` builds React's, into a directory of its own.
import vue from '@vitejs/plugin-vue';
import { defineConfig } from 'vite';

export default defineConfig({
    plugins: [vue()],
    build: {
        outDir: 'dist/vue/halogen-extensions',
        emptyOutDir: true,
        manifest: 'manifest.json',
        lib: {
            entry: 'vue/halogen-extensions.ts',
            formats: ['es'],
            fileName: () => 'extensions.js',
        },
        rolldownOptions: {
            external: [
                '@halogenhq/core',
                '@halogenhq/core/registry',
                '@inertiajs/core',
                '@tiptap/core',
                'vue',
                '@inertiajs/vue3',
                '@halogenhq/vue',
                /^@ui-sdk\//,
            ],
        },
    },
});
