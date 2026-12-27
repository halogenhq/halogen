import { defineConfig } from 'vite';

// Builds the plugin's asset module with Leaflet in it, and beside it the manifest that the panel versions its chunks by.
export default defineConfig({
    build: {
        manifest: 'manifest.json',
        license: { fileName: 'licenses.md' },
        lib: { entry: 'src/maps.js', formats: ['es'], fileName: () => 'maps.js' },
        rolldownOptions: {
            external: ['@halogenhq/core/registry'],
            output: { chunkFileNames: '[name].js' },
        },
    },
});
