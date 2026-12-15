import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { fileURLToPath } from 'node:url';
import { defaultClientConditions, defineConfig } from 'vite';

// The docs' preview frame (`preview/`), which the website builds from its copy of the repository and embeds in each
// docs page that has a preview. It isn't part of the panel's bundle (`vite.config.ts`) or the published package. Its
// paths are relative, so the site serves it from any folder: `vite build --config vite.preview.config.ts --outDir
// <folder>`.
export default defineConfig({
    root: fileURLToPath(new URL('./preview', import.meta.url)),
    base: './',
    publicDir: false,
    plugins: [react(), tailwindcss()],
    resolve: {
        alias: [
            { find: '@', replacement: fileURLToPath(new URL('./src', import.meta.url)) },
            // The registry's components import the package's `cn`, and take the panel's.
            { find: /^cn$/, replacement: fileURLToPath(new URL('./src/lib/cn.ts', import.meta.url)) },
        ],
        conditions: ['@halogenhq/source', ...defaultClientConditions],
    },
    build: {
        outDir: fileURLToPath(new URL('./preview/dist', import.meta.url)),
        emptyOutDir: true,
        assetsInlineLimit: 0,
    },
});
