import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { createRequire } from 'node:module';
import { basename } from 'node:path';
import { fileURLToPath } from 'node:url';
import { defineConfig, type Plugin } from 'vite';

// The modules that a host's asset module (`Panel::asset_module`) imports by bare specifier, which the page's import map
// resolves to these entries (`SHARED_MODULES` in `crates/halogen/src/plugin.rs`), so that the host's components share
// the panel's module instances: one React, one Inertia router, one registry. Each is an entry of the build beside
// `app.js`, which the page loads as `app.js?id=<hash>` (`vendor_asset`). Rolldown keeps every entry's signature
// (`preserveEntrySignatures: 'strict'`), so it never moves a shared module into an entry: the entries and the page
// chunks import the shared chunks, and no chunk imports `app.js` or `runtime/*.js`, which would load a second instance.
const runtime = {
    'runtime/inertia-react': '@inertiajs/react',
    'runtime/halogen': '/src/index.ts',
    'runtime/halogen-registry': '/src/registry.ts',
};

// React ships CommonJS, whose names an ES module must spell out, so its entries are modules that list the names that
// the installed version exports.
const require = createRequire(import.meta.url);
const reactPrefix = '\0halogen-react:';
const reactRuntime = {
    'runtime/react': 'react',
    'runtime/react-jsx-runtime': 'react/jsx-runtime',
    'runtime/react-dom': 'react-dom',
};

function reactEntries(): Plugin {
    return {
        name: 'halogen:react-entries',
        resolveId: (id) => (id.startsWith(reactPrefix) ? id : null),
        load(id) {
            if (!id.startsWith(reactPrefix)) return null;
            const specifier = id.slice(reactPrefix.length);
            const names = Object.keys(require(specifier)).filter((name) => /^[A-Za-z_$][\w$]*$/.test(name));
            return `import module from '${specifier}';\nexport default module;\nexport const { ${names.join(', ')} } = module;`;
        },
    };
}

// Lucide's `DynamicIcon` loads each icon as its own chunk through a map of every icon, and an icon that the renderer
// imports by name is a chunk of its own too, since the map imports it as well. Each icon chunk is named by its content
// hash, which the panel serves `immutable`, so a browser fetches an icon once per release and never revalidates it.
const iconModule = /[\\/]lucide-react[\\/]dist[\\/]esm[\\/]icons[\\/]/;

// The runtime that every icon chunk imports, with the React it needs, in a chunk that changes only with Lucide, React
// or Rolldown, so the icon chunks keep their hashes, and the browser its cached copies, when the panel's code changes.
const lucideRuntime = /[\\/]lucide-react[\\/]dist[\\/]esm[\\/](createLucideIcon|Icon|context|shared[\\/])/;

// The shell, `src/app.tsx` with everything it imports, which every page loads. In one chunk the first load is one
// request after `app.js`, and its modules compress together; `app.js`, whose signature is strict, becomes the facade
// that imports it.
const shell = /[\\/]src[\\/]app\.tsx$/;

// UI SDK's input and the form behavior that every control reads (the field's context, the text and toggle controls),
// with the panel's field and input, in one chunk, which takes along the UI SDK kernel that they import. Split by the
// controls that each lazy chunk uses, they load as several chunks that compress apart, and the posts list, View and
// Edit each load more.
const formControls =
    /[\\/](@ui-sdk[\\/](react[\\/]dist[\\/](input|field-context|text-control)\.js$|core[\\/]dist[\\/](components[\\/]input|foundation[\\/]forms)[\\/])|src[\\/]components[\\/]ui[\\/](field|input)\.tsx$)/;

/** Whether a chunk is one icon, or the facade of an icon that another chunk also imports statically. */
function isIcon(chunk: { facadeModuleId: string | null; moduleIds: string[] }): boolean {
    const ids = chunk.facadeModuleId ? [chunk.facadeModuleId, ...chunk.moduleIds] : chunk.moduleIds;
    return ids.length > 0 && ids.every((id) => iconModule.test(id));
}

export default defineConfig({
    base: '/vendor/halogen/',
    publicDir: false,
    plugins: [react(), tailwindcss(), reactEntries()],
    resolve: { alias: { '@': fileURLToPath(new URL('./src', import.meta.url)) } },
    build: {
        outDir: '../../crates/halogen/dist',
        emptyOutDir: true,
        // Every font is a file of its own: the panel's `font-src 'self'` refuses a `data:` URL.
        assetsInlineLimit: 0,
        // An icon chunk needs only the icon runtime, which the sidebar has loaded, so the map of every icon lists no
        // chunks to preload with it.
        modulePreload: { resolveDependencies: (file, deps) => (file.startsWith('assets/icons/') ? [] : deps) },
        rolldownOptions: {
            preserveEntrySignatures: 'strict',
            input: {
                app: '/src/app.tsx',
                // The stylesheets are entries of their own, as a Laravel app's are, so that no script loads them: the
                // panel links `fonts.css` and `app.css`, or the host's theme in place of `app.css` (`Panel::theme`).
                stylesheet: '/src/css/app.css',
                fonts: '/src/css/fonts.css',
                ...runtime,
                ...Object.fromEntries(
                    Object.entries(reactRuntime).map(([name, specifier]) => [name, reactPrefix + specifier]),
                ),
            },
            output: {
                entryFileNames: '[name].js',
                chunkFileNames: (chunk) =>
                    isIcon(chunk) ? 'assets/icons/[name]-[hash].js' : 'assets/[name]-[hash].js',
                // The stylesheets keep their sources' names, which the panel loads at their `?id=` hashes.
                assetFileNames: (asset) => {
                    const source = asset.originalFileNames?.[0];
                    return source?.startsWith('src/css/') ? basename(source) : 'assets/[name]-[hash][extname]';
                },
                codeSplitting: {
                    groups: [
                        { name: 'icon-runtime', test: lucideRuntime, priority: 1 },
                        { name: 'app', test: shell },
                        { name: 'field', test: formControls },
                    ],
                },
            },
        },
    },
});
