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

// Lucide's `DynamicIcon` loads each icon as its own chunk through a map of every icon. Icon chunks are named after
// the icon and preload nothing, which keeps the map small: `embed!` serves unversioned files with `no-cache` and an
// ETag, so a hash in the name would buy no caching, and an icon needs only chunks the sidebar has already loaded.
const iconModule = /[\\/]lucide-react[\\/]dist[\\/]esm[\\/]icons[\\/]/;

/** Whether a chunk is one icon, or the facade of an icon that another chunk also imports statically. */
function isIcon(chunk: { facadeModuleId: string | null; moduleIds: string[] }): boolean {
    const ids = chunk.facadeModuleId ? [chunk.facadeModuleId, ...chunk.moduleIds] : chunk.moduleIds;
    return ids.length > 0 && ids.every((id) => iconModule.test(id));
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
        modulePreload: { resolveDependencies: (file, deps) => (file.startsWith('assets/icons/') ? [] : deps) },
        rolldownOptions: {
            input: { app: entry },
            output: {
                entryFileNames: 'app.js',
                chunkFileNames: (chunk) => (isIcon(chunk) ? 'assets/icons/[name].js' : 'assets/[name]-[hash].js'),
                assetFileNames: (asset) =>
                    asset.names?.[0]?.endsWith('.css') ? 'app.css' : 'assets/[name]-[hash][extname]',
                codeSplitting: { groups: [{ name: 'app', test: /[\\/]src[\\/]app\.tsx$/ }] },
            },
        },
    },
});
