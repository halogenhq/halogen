import { defineConfig } from 'vite';

// Builds the plugin's asset module with Lit and the pad in it, and beside it the manifest that the panel versions its
// chunks by.
export default defineConfig({
    build: {
        manifest: 'manifest.json',
        license: { fileName: 'licenses.md' },
        lib: { entry: 'src/signature.js', formats: ['es'], fileName: () => 'signature.js' },
        rolldownOptions: {
            external: ['@halogenhq/core', '@halogenhq/core/registry'],
            output: { chunkFileNames: '[name].js' },
        },
    },
});
