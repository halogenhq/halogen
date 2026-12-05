import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { createRequire } from 'node:module';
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

// The modules that a host's asset module (`Panel::asset_module`) imports by bare specifier, which the page's import map
// resolves to these entries (`SHARED_MODULES` in `crates/halogen/src/custom.rs`), so that the host's components share
// the panel's module instances: one React, one Inertia router, one registry. Like `app.js`, each entry is a facade over
// the shared chunks, which the panel's own chunks import directly. React ships CommonJS, whose names an ES module must
// spell out, so its facades list the names that the installed version exports.
const require = createRequire(import.meta.url);
const runtimePrefix = '\0halogen-runtime:';

function commonJs(specifier: string): string {
    const names = Object.keys(require(specifier)).filter((name) => /^[A-Za-z_$][\w$]*$/.test(name));
    return `import module from '${specifier}';\nexport default module;\nexport const { ${names.join(', ')} } = module;`;
}

const runtime: Record<string, () => string> = {
    'runtime/react': () => commonJs('react'),
    'runtime/react-jsx-runtime': () => commonJs('react/jsx-runtime'),
    'runtime/react-dom': () => commonJs('react-dom'),
    'runtime/inertia-react': () => "export * from '@inertiajs/react';",
    'runtime/halogen': () => "export * from '/src/index.ts';",
    'runtime/halogen-registry': () => "export * from '/src/registry.ts';",
};

function runtimeEntries(): Plugin {
    return {
        name: 'halogen:runtime-entries',
        resolveId: (id) => (id.startsWith(runtimePrefix) ? id : null),
        load: (id) => (id.startsWith(runtimePrefix) ? runtime[id.slice(runtimePrefix.length)]() : null),
    };
}

// Sonner adds its stylesheet as a `<style>` element when it loads, without the nonce that the panel's strict
// `style-src-elem` asks for, and takes no option to stop. `app.css` imports the same stylesheet, so its injection
// becomes a no-op; the build fails if a new sonner changes the function, rather than shipping a refused style.
const sonnerInjection = 'function __insertCSS(code) {';

function sonnerWithoutInjectedCss(): Plugin {
    return {
        name: 'halogen:sonner-without-injected-css',
        transform(code, id) {
            if (!/[\\/]node_modules[\\/]sonner[\\/]dist[\\/]index\.mjs$/.test(id)) return null;
            if (!code.includes(sonnerInjection))
                throw new Error("sonner's `__insertCSS` changed: update vite.config.ts");
            return code.replace(sonnerInjection, `${sonnerInjection} return;`);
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

/** Whether a chunk is one icon, or the facade of an icon that another chunk also imports statically. */
function isIcon(chunk: { facadeModuleId: string | null; moduleIds: string[] }): boolean {
    const ids = chunk.facadeModuleId ? [chunk.facadeModuleId, ...chunk.moduleIds] : chunk.moduleIds;
    return ids.length > 0 && ids.every((id) => iconModule.test(id));
}

export default defineConfig({
    base: '/vendor/halogen/',
    publicDir: false,
    plugins: [react(), tailwindcss(), facadeEntry(), runtimeEntries(), sonnerWithoutInjectedCss()],
    resolve: { alias: { '@': fileURLToPath(new URL('./src', import.meta.url)) } },
    build: {
        outDir: '../../crates/halogen/dist',
        emptyOutDir: true,
        cssCodeSplit: false,
        // Every font is a file of its own: the panel's `font-src 'self'` refuses a `data:` URL.
        assetsInlineLimit: 0,
        // An icon chunk needs only the icon runtime, which the sidebar has loaded, so the map of every icon lists no
        // chunks to preload with it.
        modulePreload: { resolveDependencies: (file, deps) => (file.startsWith('assets/icons/') ? [] : deps) },
        rolldownOptions: {
            // Vite drops the exports of an application's entries, which the runtime entries exist for.
            preserveEntrySignatures: 'exports-only',
            input: {
                app: entry,
                ...Object.fromEntries(Object.keys(runtime).map((name) => [name, runtimePrefix + name])),
            },
            output: {
                entryFileNames: (chunk) => (chunk.name === 'app' ? 'app.js' : '[name].js'),
                chunkFileNames: (chunk) =>
                    isIcon(chunk) ? 'assets/icons/[name]-[hash].js' : 'assets/[name]-[hash].js',
                assetFileNames: (asset) =>
                    asset.names?.[0]?.endsWith('.css') ? 'app.css' : 'assets/[name]-[hash][extname]',
                codeSplitting: {
                    groups: [
                        { name: 'icon-runtime', test: lucideRuntime, priority: 1 },
                        { name: 'app', test: /[\\/]src[\\/]app\.tsx$/ },
                    ],
                },
            },
        },
    },
});
