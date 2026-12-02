import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { fileURLToPath } from 'node:url';
import { defineConfig, type Plugin } from 'vite';

// The page loads `app.js?id=<hash>` (`vendor_asset`). A chunk that imported `../app.js` would get a second module
// instance without the query, so `app.js` is a facade: it only imports the hashed `assets/app-*.js` shell chunk, and
// the page chunks share code through that chunk instead. An entry module can't join a chunk group, hence the facade.
const entry = '\0halogen-entry';

function facadeEntry(): Plugin {
    return {
        name: 'halogen:facade-entry',
        resolveId: (id) => (id === entry ? id : null),
        load: (id) => (id === entry ? "import '/src/app.tsx';" : null),
    };
}

export default defineConfig({
    base: '/vendor/halogen/',
    publicDir: false,
    plugins: [react(), tailwindcss(), facadeEntry()],
    resolve: { alias: { '@': fileURLToPath(new URL('./src', import.meta.url)) } },
    build: {
        outDir: '../../crates/halogen/dist',
        emptyOutDir: true,
        cssCodeSplit: false,
        rolldownOptions: {
            input: { app: entry },
            output: {
                entryFileNames: 'app.js',
                chunkFileNames: 'assets/[name]-[hash].js',
                assetFileNames: (asset) =>
                    asset.names?.[0]?.endsWith('.css') ? 'app.css' : 'assets/[name]-[hash][extname]',
                codeSplitting: { groups: [{ name: 'app', test: /[\\/]src[\\/]app\.tsx$/ }] },
            },
        },
    },
});
