import tailwindcss from '@tailwindcss/vite';
import vue from '@vitejs/plugin-vue';
import { fileURLToPath } from 'node:url';
import { defaultClientConditions, defineConfig, type Plugin } from 'vite';
import { compression } from 'vite-plugin-compression2';
import { VERSION } from '../core/src/version';
import { lucideIcons } from './lucide.config.ts';

// The modules that a host's asset module (`Panel::asset_module`) imports by bare specifier, which the page's import map
// resolves to these entries, so that the host's components share the panel's module instances: one core, one registry,
// one Inertia router, one TipTap core, on which a rich editor's extensions run, and one Vue. Halogen names the first
// four for every renderer (`SHARED_MODULES` in `rust/halogen/src/plugin.rs`), and this renderer the rest. Each is an
// entry of the build beside `app.js`, which the page loads as `app.js?id=<hash>` (`vendor_asset`). Rolldown keeps every
// entry's signature (`preserveEntrySignatures: 'strict'`), so it never moves a shared module into an entry: the entries
// and the page chunks import the shared chunks, and no chunk imports `app.js` or `runtime/*.js`, which would load a
// second instance.
const runtime = {
    'runtime/halogen-core': '@halogenhq/core',
    'runtime/halogen-core-registry': '@halogenhq/core/registry',
    'runtime/inertia-core': '@inertiajs/core',
    'runtime/tiptap-core': '@tiptap/core',
    'runtime/vue': 'vue',
    'runtime/inertia-vue3': '@inertiajs/vue3',
    'runtime/halogen-vue': '/src/index.ts',
};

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

// Matches a module by a part of its path, whatever separates the directories.
const modules = (...paths: string[]) => new RegExp(paths.join('|').replaceAll('/', '[\\\\/]'));

// The bundle, cut by what a page is rather than by which chunks share a module. A group takes the modules that its
// `test` names with all that they import, but what a group above it has taken: a chunk imports only chunks of the groups
// above its own, so no two import each other. The pages stay out of the groups, since the backends look each one up in
// the manifest to preload it, and so does what loads on use: a control, an editor, a dialog. A module that no `test`
// names goes to the first group that imports it, so a page can come to load a group that it has no other use for.
const groups = [
    // Changes with Vue and Lucide alone. The icons' chunks import Lucide's runtime, so they keep their hashes, and the
    // browser its copies, when the panel's code changes.
    {
        name: 'vue',
        test: modules(
            '/node_modules/(vue|@vue)/',
            '/@lucide/vue/dist/esm/(createLucideIcon|Icon|context|shared/|defaultAttributes)',
        ),
    },
    // What every page runs on, with Inertia and core, whose two entries the import map gives to a host's module.
    { name: 'app', test: modules('/core/src/(index|registry)\\.ts$', '/vue/src/app\\.ts$') },
    // What a guest page and the panel's layout both draw with: UI SDK's kernel, the primitives, and the icons of the form,
    // which the panel's pages draw too. The input group and its textarea are two, which the assistant's composer and a
    // discussion's load without the form's group.
    {
        name: 'base',
        test: modules(
            '/@lucide/vue/dist/esm/icons/(check|chevron-down|circle-check|circle-exclamation-point|circle-x|copy|eye|eye-off|info|loader-circle)\\.m?js$',
            '/@ui-sdk/core/dist/page/overlays/',
            '/@ui-sdk/core/dist/foundation/(focus|number|platform)/',
            '/@ui-sdk/core/dist/foundation/drag-and-drop/pointer\\.js$',
            '/vue/src/components/(brand-logo|environment-indicator|patterns/button|fields/grid|form/field-placeholder)/',
            '/vue/src/components/(icon|patterns/(spinner|status-badge))\\.vue',
            '/vue/src/components/ui/(avatar|button|card|checkbox|collapsible|field|input|input-group|separator|skeleton|textarea|tooltip)/',
            '/vue/src/lib/(clipboard|format|use-snapshot|writes)\\.ts$',
        ),
    },
    // The other icons that the renderer imports by name, which a guest page never draws. Only the map of every icon
    // imports the rest, each as a chunk of its own, which `DynamicIcon` loads for a name that no response carries the
    // drawing of.
    { name: 'icons', test: modules('/@lucide/vue/dist/esm/icons/'), minShareCount: 2 },
    // The form, and the layout of the guest pages. Login takes nothing from the groups below.
    {
        name: 'form',
        test: modules(
            '/vue/src/components/auth-link/',
            '/vue/src/components/(submit-button|form/form-renderer)\\.vue',
            '/vue/src/lib/use-form-store\\.ts$',
            '/vue/src/layouts/auth-layout\\.vue',
        ),
    },
    // What every page of the panel draws: the shell, a page's sub-navigation and its widgets, which the dashboard
    // loads with nothing else. A list's record props join them, which the assistant reads on any page without the
    // list's chunk, and core's dates and progress with the sparkline, which a stat shows as a column does, so that a widget
    // waits for no list's chunk.
    {
        name: 'panel',
        test: modules(
            '/core/src/(formatted-date|progress|record-props)\\.ts$',
            '/vue/src/components/(widgets/widget|patterns/filter-button)/',
            '/vue/src/components/(sub-navigation|patterns/(empty-state|sparkline))\\.vue',
            '/vue/src/layouts/app-layout\\.vue',
        ),
    },
    // What a modal, a confirmation or a dialog draws, which load together whichever one a page opens: one chunk of them,
    // apart from the shell, rather than one for each. The modals themselves load on intent, in chunks of their own.
    {
        name: 'overlays',
        test: modules(
            '/core/src/record-modal\\.ts$',
            '/vue/src/components/patterns/responsive-dialog/',
            '/vue/src/components/ui/(alert-dialog|badge|dialog)/',
        ),
    },
    // What a resource's pages share: their header actions, a record's place in its list, the cells of a column or an
    // entry, a table's rows, the form's width, which the relation managers under it take, and the managers' loading
    // table, each of which would be a chunk of its own between the pages, the managers' tabs and their table. A
    // discussion, which a page opens on intent, stays out of every group, in a chunk of its own.
    {
        name: 'records',
        test: modules(
            '/core/src/(heading|rows|table-pagination)\\.ts$',
            '/vue/src/components/(actions/header-actions|ui/table)/',
            '/vue/src/components/(create-link|record-navigation|relation-managers/manager-skeleton)\\.vue',
            '/vue/src/components/columns/(color|icon|image|progress|sparkline|text)-column[/.]',
            '/vue/src/lib/(form-width|record-header|use-row-navigation)\\.ts$',
        ),
    },
    // UI SDK's list box, behind the select and each combobox.
    { name: 'lists', test: modules('/vue/src/components/ui/select/') },
    // Create and Edit: the resource's form, with its live record and the assistant's suggestions.
    { name: 'record-form', test: modules('/vue/src/components/form/resource-form/') },
    // View: the record's entries and its activity.
    { name: 'record', test: modules('/vue/src/components/(activity-timeline/|record-view\\.vue)') },
    // The list, which a widget and a relation manager load on use.
    { name: 'table', test: modules('/vue/src/components/table/data-table[/.]') },
];

// The contract's names of the stylesheet entries' CSS, which Rolldown names after the entries.
const stylesheets: Record<string, string> = { 'stylesheet.css': 'app.css', 'fonts.css': 'fonts.css' };

export default defineConfig({
    base: '/vendor/halogen-vue/',
    publicDir: false,
    plugins: [
        vue(),
        tailwindcss(),
        schemaVersion(),
        // Each script and stylesheet has its Brotli copy beside it, as `app.js.br`, which the backends serve as it is. An
        // icon, under a kilobyte, gains nothing from one.
        compression({ algorithms: ['brotliCompress'], include: /\.(js|css)$/, threshold: 1024 }),
    ],
    // The panel's components have no options API of their own, but a host's component may.
    define: { __VUE_PROD_DEVTOOLS__: 'false' },
    resolve: {
        alias: [
            { find: '@', replacement: fileURLToPath(new URL('./src', import.meta.url)) },
            // The registry's components import the package's `cn`, and take the panel's.
            { find: /^cn$/, replacement: fileURLToPath(new URL('./src/lib/cn.ts', import.meta.url)) },
            { find: 'lucide', replacement: lucideIcons },
        ],
        // `@halogenhq/core` resolves to its sources, so the panel bundles core's modules rather than its library build.
        conditions: ['@halogenhq/source', ...defaultClientConditions],
    },
    build: {
        outDir: 'dist/panel',
        emptyOutDir: true,
        // The manifest of every entry and chunk, which the renderer contract requires beside the entries.
        manifest: 'manifest.json',
        // The licenses of the packages that the scripts hold, which ask for their notice in every copy.
        license: { fileName: 'licenses.md' },
        // Every font is a file of its own: the panel's `font-src 'self'` refuses a `data:` URL.
        assetsInlineLimit: 0,
        rolldownOptions: {
            preserveEntrySignatures: 'strict',
            input: {
                app: '/src/app.ts',
                // The stylesheets are entries of their own, as a Laravel app's are, so that no script loads them: the
                // panel links `fonts.css`, core's fonts, and `app.css`, or the host's theme in place of `app.css`
                // (`Panel::theme`).
                stylesheet: '/src/css/app.css',
                fonts: '@halogenhq/core/fonts.css',
                ...runtime,
            },
            output: {
                entryFileNames: '[name].js',
                // The stylesheets take the contract's names, which the panel loads at their `?id=` hashes.
                assetFileNames: (asset) => stylesheets[asset.names[0]] ?? 'assets/[name]-[hash][extname]',
                codeSplitting: { groups },
            },
        },
    },
});
