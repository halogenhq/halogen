// Builds the panel's asset module, `resources/js/halogen-extensions.ts`, into `public/build`: `npm run build:halogen`
// once, or `npm run watch:halogen` on each change. The panel loads it at `/build/halogen-extensions.js`, and each
// component's chunk, which loads with its first use, from `public/build/halogen`.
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
        outDir: 'public/build',
        emptyOutDir: false,
        lib: {
            entry: 'resources/js/halogen-extensions.ts',
            formats: ['es'],
            fileName: () => 'halogen-extensions.js',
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
            // The panel versions each file by its content, so the chunks keep their names from build to build.
            output: { chunkFileNames: 'halogen/[name].js' },
        },
    },
});
