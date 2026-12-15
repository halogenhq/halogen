import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import { defaultClientConditions, defineConfig, type Plugin } from 'vite';
import { compression } from 'vite-plugin-compression2';
import { VERSION } from '../core/src/version';

// The modules that a host's asset module (`Panel::asset_module`) imports by bare specifier, which the page's import map
// resolves to these entries, so that the host's components share the panel's module instances: one core, one registry,
// one Inertia router, one React, and one TipTap core, on which a rich editor plugin's extensions run. Halogen names the first three for every renderer (`SHARED_MODULES` in
// `rust/halogen/src/plugin.rs`), and this renderer the rest (`halogen_react::React`'s `SHARED_MODULES`). Each is an
// entry of the build beside `app.js`, which the page loads as `app.js?id=<hash>` (`vendor_asset`). Rolldown keeps every
// entry's signature (`preserveEntrySignatures: 'strict'`), so it never moves a shared module into an entry: the entries
// and the page chunks import the shared chunks, and no chunk imports `app.js` or `runtime/*.js`, which would load a
// second instance.
const runtime = {
    'runtime/halogen-core': '@halogenhq/core',
    'runtime/halogen-core-registry': '@halogenhq/core/registry',
    'runtime/inertia-core': '@inertiajs/core',
    'runtime/inertia-react': '@inertiajs/react',
    'runtime/halogen-react': '/src/index.ts',
    'runtime/tiptap-core': '@tiptap/core',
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

// The bundle's `version.json`, the schema version that the panel's boot reads to refuse a bundle that core built for
// another version.
function schemaVersion(): Plugin {
    return {
        name: 'halogen:schema-version',
        generateBundle() {
            this.emitFile({
                type: 'asset',
                fileName: 'version.json',
                source: `${JSON.stringify({ schema: VERSION })}\n`,
            });
        },
    };
}

// Lucide's `DynamicIcon` loads each icon as its own chunk through a map of every icon. The chunk is named by its content
// hash, which the panel serves `immutable`, so a browser fetches an icon once per release and never revalidates it.
const iconModule = /[\\/]lucide-react[\\/]dist[\\/]esm[\\/]icons[\\/]/;

// Matches a module by a part of its path, whatever separates the directories.
const modules = (...paths: string[]) => new RegExp(paths.join('|').replaceAll('/', '[\\\\/]'));

// The bundle, cut by what a page is rather than by which chunks share a module. A group takes the modules that its
// `test` names with all that they import, but what a group above it has taken: a chunk imports only chunks of the groups
// above its own, so no two import each other. The pages stay out of the groups, since the backends look each one up in
// the manifest to preload it, and so does what loads on use: a control, an editor, a dialog. A module that no `test`
// names goes to the first group that imports it, so a page can come to load a group that it has no other use for. Its
// budget catches that.
const groups = [
    // Changes with React and Lucide alone. The icons' chunks import Lucide's runtime, so they keep their hashes, and the
    // browser its copies, when the panel's code changes.
    {
        name: 'react',
        test: modules(
            '/node_modules/(react|react-dom|scheduler|use-sync-external-store)/',
            '/lucide-react/dist/esm/(createLucideIcon|Icon|context|shared/)',
        ),
    },
    // The icons that the renderer imports by name. Only the map of every icon imports the others.
    { name: 'icons', test: iconModule, minShareCount: 2 },
    // What every page runs on, with Inertia and core, whose two entries the import map gives to a host's module.
    { name: 'app', test: modules('/core/src/(index|registry)\\.ts$', '/react/src/app\\.tsx$') },
    // What a guest page and the panel's layout both draw with: UI SDK's kernel and the primitives.
    {
        name: 'base',
        test: modules(
            '/@ui-sdk/core/dist/page/overlays/',
            '/@ui-sdk/core/dist/foundation/(focus|number|platform)/',
            '/@ui-sdk/core/dist/foundation/drag-and-drop/pointer\\.js$',
            '/react/src/components/(brand-logo|icon|fields/grid|form/field-placeholder)\\.tsx$',
            '/react/src/components/fields/control-state\\.ts$',
            '/react/src/components/ui/(avatar|button|card|checkbox|collapsible|field|input|separator|skeleton|tooltip)\\.tsx$',
            '/react/src/lib/(clipboard|format|writes)\\.ts$',
        ),
    },
    // The form, and the layout of the guest pages. Login takes nothing from the groups below.
    {
        name: 'form',
        test: modules(
            '/react/src/components/(auth-link|submit-button|form/form-renderer)\\.tsx$',
            '/react/src/hooks/use-form-store\\.ts$',
            '/react/src/layouts/auth-layout\\.tsx$',
        ),
    },
    // What the panel's pages share.
    {
        name: 'panel',
        test: modules(
            '/core/src/(discussions|heading|record-modal|rows|table-pagination)\\.ts$',
            '/react/src/components/(create-link|sub-navigation|actions/header-actions|discussions/discussion-button|widgets/widget)\\.tsx$',
            '/react/src/components/columns/(color|icon|image|text)-column\\.tsx$',
            '/react/src/components/patterns/(empty-state|filter-button|responsive-dialog)\\.tsx$',
            '/react/src/components/ui/(alert-dialog|badge|table)\\.tsx$',
            '/react/src/hooks/use-row-navigation\\.ts$',
            '/react/src/layouts/app-layout\\.tsx$',
            '/react/src/lib/modal-width\\.ts$',
        ),
    },
    // UI SDK's list box, behind the select and each combobox, and the drag and drop that reorders.
    { name: 'lists', test: modules('/react/src/components/(fields/sortable|ui/select)\\.tsx$') },
    // Create, Edit and View.
    {
        name: 'record',
        test: modules(
            '/react/src/components/(activity-timeline|record-view|form/resource-form|relation-managers/relation-managers)\\.tsx$',
        ),
    },
    // The list, which a widget and a relation manager load on use.
    { name: 'table', test: modules('/react/src/components/table/data-table\\.tsx$') },
];

// The contract's names of the stylesheet entries' CSS, which Rolldown names after the entries.
const stylesheets: Record<string, string> = { 'stylesheet.css': 'app.css', 'fonts.css': 'fonts.css' };

function isIcon({ facadeModuleId }: { facadeModuleId: string | null }): boolean {
    return facadeModuleId !== null && iconModule.test(facadeModuleId);
}

export default defineConfig({
    base: '/vendor/halogen-react/',
    publicDir: false,
    plugins: [
        react(),
        tailwindcss(),
        reactEntries(),
        schemaVersion(),
        // Each script and stylesheet has its Brotli copy beside it, as `app.js.br`, which the backends serve as it is. An
        // icon, under a kilobyte, gains nothing from one.
        compression({ algorithms: ['brotliCompress'], include: /\.(js|css)$/, threshold: 1024 }),
    ],
    resolve: {
        alias: [
            { find: '@', replacement: fileURLToPath(new URL('./src', import.meta.url)) },
            // The registry's components import the package's `cn`, and take the panel's.
            { find: /^cn$/, replacement: fileURLToPath(new URL('./src/lib/cn.ts', import.meta.url)) },
        ],
        // `@halogenhq/core` resolves to its sources, so the panel bundles core's modules rather than its library build.
        conditions: ['@halogenhq/source', ...defaultClientConditions],
    },
    build: {
        // The panel's bundle, which CI copies into each backend's renderer package, as `rust/halogen-react/dist`.
        outDir: 'dist/panel',
        emptyOutDir: true,
        // The manifest of every entry and chunk, which the renderer contract requires beside the entries.
        manifest: 'manifest.json',
        // Every font is a file of its own: the panel's `font-src 'self'` refuses a `data:` URL.
        assetsInlineLimit: 0,
        // An icon needs only Lucide's runtime, which every page has loaded, so the map of every icon lists no chunks to
        // preload with it.
        modulePreload: { resolveDependencies: (file, deps) => (file.startsWith('assets/icons') ? [] : deps) },
        rolldownOptions: {
            preserveEntrySignatures: 'strict',
            input: {
                app: '/src/app.tsx',
                // The stylesheets are entries of their own, as a Laravel app's are, so that no script loads them: the
                // panel links `fonts.css`, core's fonts, and `app.css`, or the host's theme in place of `app.css`
                // (`Panel::theme`).
                stylesheet: '/src/css/app.css',
                fonts: '@halogenhq/core/fonts.css',
                ...runtime,
                ...Object.fromEntries(
                    Object.entries(reactRuntime).map(([name, specifier]) => [name, reactPrefix + specifier]),
                ),
            },
            output: {
                entryFileNames: '[name].js',
                chunkFileNames: (chunk) =>
                    isIcon(chunk) ? 'assets/icons/[name]-[hash].js' : 'assets/[name]-[hash].js',
                // The stylesheets take the contract's names, which the panel loads at their `?id=` hashes.
                assetFileNames: (asset) => stylesheets[asset.names[0]] ?? 'assets/[name]-[hash][extname]',
                codeSplitting: { groups },
            },
        },
    },
});
