import { defineConfig } from 'vite';

// Builds the plugin's asset module, and beside it the manifest that the panel versions its chunks by.
export default defineConfig({
    build: {
        manifest: 'manifest.json',
        lib: { entry: 'src/email-texts.js', formats: ['es'], fileName: () => 'email-texts.js' },
        rolldownOptions: {
            external: ['@halogenhq/core/registry'],
            output: { chunkFileNames: '[name].js' },
        },
    },
});
