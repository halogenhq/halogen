import react from '@vitejs/plugin-react';
import { fileURLToPath } from 'node:url';
import { defaultServerConditions, defineConfig } from 'vite';

const path = (file: string) => fileURLToPath(new URL(file, import.meta.url));

// What the server's markup holds the place of until the browser draws it (`BrowserSuspense`), and what opens on use.
const browserOnly = [
    'components/loaded-icon',
    'components/discussions/discussion-sheet',
    'components/entries/(?:code-entry|rich-text)',
    'components/fields/(?:code-editor|markdown-editor|rich-editor)',
    'components/shell/(?:command-palette|shortcut-sheet)',
    'components/toaster',
    'components/widgets/chart-drawing',
];

// `ssr.js`, the panel's pages for Inertia's server-side rendering: one file beside the panel's bundle, with every
// package it needs, which `halogen:ssr` writes into the application and Node runs there. `npm run build` adds it to what
// `vite build` wrote.
export default defineConfig({
    publicDir: false,
    plugins: [react()],
    // A server's build reads it as it runs, and the production React is the one that this bundles.
    define: { 'process.env.NODE_ENV': JSON.stringify('production') },
    resolve: {
        alias: [
            { find: new RegExp(`^@/(?:${browserOnly.join('|')})$`), replacement: path('./src/lib/browser-only.ts') },
            { find: 'pusher-js', replacement: path('./src/lib/browser-only.ts') },
            { find: '@', replacement: path('./src') },
            { find: /^cn$/, replacement: path('./src/lib/cn.ts') },
        ],
    },
    ssr: {
        noExternal: true,
        resolve: { conditions: ['@halogenhq/source', ...defaultServerConditions] },
    },
    build: {
        ssr: 'src/ssr.ts',
        outDir: 'dist/panel',
        emptyOutDir: false,
        minify: true,
        rolldownOptions: { output: { entryFileNames: 'ssr.js', codeSplitting: false } },
    },
});
