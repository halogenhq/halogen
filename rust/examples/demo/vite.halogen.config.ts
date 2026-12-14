// Builds the panel's asset module, `resources/js/halogen-extensions.ts`, into `public/build/halogen-extensions`, with the
// Vite manifest that the panel reads beside it: `npm run build:halogen` once, or `npm run watch:halogen` on each change.
// The panel loads it at `/build/halogen-extensions/extensions.js`, and each component's chunk, named by its content's
// hash, with its first use.
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

// The modules that the panel's import map resolves to its own stay external, so that the components share the panel's
// core, router and React. UI SDK stays external too, so that a direct import of it fails as the module loads rather
// than bundling a second copy of its core: compose the primitives that `@halogenhq/react` exports.
export default defineConfig({
    plugins: [react()],
    // The build writes into the public directory, so it copies none of it there.
    publicDir: false,
    build: {
        outDir: 'public/build/halogen-extensions',
        // The directory is the module's own, so no chunk of an earlier build stays behind.
        emptyOutDir: true,
        // The panel versions the module by this manifest and loads the chunks that it lists.
        manifest: 'manifest.json',
        lib: {
            entry: 'resources/js/halogen-extensions.ts',
            formats: ['es'],
            fileName: () => 'extensions.js',
        },
        rolldownOptions: {
            external: [
                '@halogenhq/core',
                '@halogenhq/core/registry',
                '@inertiajs/core',
                'react',
                'react/jsx-runtime',
                'react-dom',
                '@inertiajs/react',
                '@halogenhq/react',
                '@tiptap/core',
                /^@ui-sdk\//,
            ],
        },
    },
});
