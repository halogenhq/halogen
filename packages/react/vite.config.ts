import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vite';

export default defineConfig({
    base: '/vendor/halogen/',
    publicDir: false,
    plugins: [react(), tailwindcss()],
    resolve: { alias: { '@': fileURLToPath(new URL('./src', import.meta.url)) } },
    build: {
        outDir: '../../crates/halogen/dist',
        emptyOutDir: true,
        cssCodeSplit: false,
        chunkSizeWarningLimit: 1024,
        rolldownOptions: {
            input: 'src/app.tsx',
            output: {
                entryFileNames: 'app.js',
                assetFileNames: (asset) =>
                    asset.names?.[0]?.endsWith('.css') ? 'app.css' : 'assets/[name]-[hash][extname]',
                codeSplitting: false,
            },
        },
    },
});
