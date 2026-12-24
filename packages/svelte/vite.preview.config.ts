import { svelte } from '@sveltejs/vite-plugin-svelte';
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { fileURLToPath } from 'node:url';
import { defaultClientConditions, defineConfig } from 'vite';
import { lucideIcons } from './lucide.config.ts';

const path = (relative: string) => fileURLToPath(new URL(relative, import.meta.url));

// The primitives beside React's (`preview/`), each renderer's in a build of its own, since both name their sources `@`.
// `npm run preview` builds the two and serves them.
export default defineConfig(({ mode }) => {
    const source = mode === 'react' ? path('../react/src') : path('./src');
    return {
        root: path('./preview'),
        base: './',
        publicDir: false,
        plugins: [mode === 'react' ? react() : svelte(), tailwindcss()],
        resolve: {
            alias: [
                { find: '@', replacement: source },
                { find: 'lucide', replacement: lucideIcons },
                { find: /^cn$/, replacement: `${source}/lib/cn.ts` },
            ],
            conditions: ['@halogenhq/source', ...defaultClientConditions],
        },
        build: {
            outDir: path(mode === 'react' ? './preview/dist/react' : './preview/dist'),
            emptyOutDir: true,
            rolldownOptions: { input: path(mode === 'react' ? './preview/react.html' : './preview/index.html') },
        },
    };
});
