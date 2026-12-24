import vue from '@vitejs/plugin-vue';
import { fileURLToPath } from 'node:url';
import { defaultServerConditions, defineConfig } from 'vite';

const path = (file: string) => fileURLToPath(new URL(file, import.meta.url));

// What the server's markup holds the place of until the browser draws it (`BrowserSuspense`), and what opens on use.
const browserOnly = [
    'components/entries/(?:code-entry|rich-text/(?:answer|rich)-text)',
    'components/fields/(?:code-editor|markdown-editor/markdown-editor|rich-editor/rich-editor)',
    'components/shell/(?:command-palette/command-palette|shortcut-sheet/shortcut-sheet)',
    'components/toaster',
    'components/widgets/chart/chart-drawing',
];

// `ssr.js`, the panel's pages for Inertia's server-side rendering: one file with every package it needs, which
// `halogen:ssr` writes into the application and Node runs there. It has a directory of its own, since only an application
// that renders on the server embeds it.
export default defineConfig({
    publicDir: false,
    plugins: [vue()],
    // A server's build reads it as it runs, and the production Vue is the one that this bundles.
    define: { 'process.env.NODE_ENV': JSON.stringify('production'), __VUE_PROD_DEVTOOLS__: 'false' },
    resolve: {
        alias: [
            {
                find: new RegExp(`^(?:@/(?:${browserOnly.join('|')})|\\./discussion-sheet)\\.vue$`),
                replacement: path('./src/lib/browser-only.ts'),
            },
            { find: '@/lib/lucide-icons', replacement: path('./src/lib/browser-only.ts') },
            { find: 'pusher-js', replacement: path('./src/lib/browser-only.ts') },
            { find: '@', replacement: path('./src') },
            { find: /^cn$/, replacement: path('./src/lib/cn.ts') },
        ],
    },
    ssr: {
        noExternal: true,
        // Without `node`, whose build of Vue brings the compiler of its templates.
        resolve: {
            conditions: ['@halogenhq/source', ...defaultServerConditions.filter((condition) => condition !== 'node')],
        },
    },
    build: {
        ssr: 'src/ssr.ts',
        outDir: 'dist/ssr',
        minify: true,
        rolldownOptions: { output: { entryFileNames: 'ssr.js', codeSplitting: false } },
    },
});
