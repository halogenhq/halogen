import { defineConfig } from 'vite';

// Builds the plugin's asset module with Lit in it, and beside it the manifest that the panel versions its chunks by.
export default defineConfig({
    build: {
        manifest: 'manifest.json',
        license: { fileName: 'licenses.md' },
        lib: { entry: 'src/media-library.js', formats: ['es'], fileName: () => 'media-library.js' },
        rolldownOptions: {
            external: ['@halogenhq/core', '@halogenhq/core/registry'],
            output: { chunkFileNames: '[name].js' },
        },
    },
});
