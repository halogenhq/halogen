import { defineConfig } from 'vite';

// Builds the plugin's asset module with Lit in it, and beside it the manifest that the panel versions its chunks by and
// the WebAssembly that reads a code from the camera, by a name that holds its hash. The license of its source comes from
// `public`.
export default defineConfig({
    base: './',
    build: {
        manifest: 'manifest.json',
        license: { fileName: 'licenses.md' },
        lib: { entry: 'src/barcodes.js', formats: ['es'], fileName: () => 'barcodes.js' },
        rolldownOptions: {
            external: ['@halogenhq/core', '@halogenhq/core/registry'],
            output: { chunkFileNames: '[name].js', assetFileNames: '[name]-[hash][extname]' },
        },
    },
});
