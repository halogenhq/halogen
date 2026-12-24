// Builds Vue's asset module as `vite.halogen.config.ts` builds React's, into a directory of its own.
import vue from '@vitejs/plugin-vue';
import { defineConfig } from 'vite';

export default defineConfig({
    plugins: [vue()],
    publicDir: false,
    build: {
        outDir: 'public/build/vue/halogen-extensions',
        emptyOutDir: true,
        manifest: 'manifest.json',
        lib: {
            entry: 'resources/vue/halogen-extensions.ts',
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
