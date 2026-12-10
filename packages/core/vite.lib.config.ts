import { readFileSync } from 'node:fs';
import { dirname, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import dts from 'unplugin-dts/vite';
import { defineConfig, type Plugin } from 'vite';
import pkg from './package.json' with { type: 'json' };

// The library build of `@halogenhq/core`, into `dist/`: `src/index.ts`, `src/registry.ts` for asset modules as
// `@halogenhq/core/registry`, `src/upload.ts`, a file field's uploads, as `@halogenhq/core/upload`, `src/image.ts`, a
// file field's image preparation, as `@halogenhq/core/image`, `src/chart.ts`, a chart widget's buckets and
// comparisons, as `@halogenhq/core/chart`, `src/import.ts`, how an import's dialog reads a file's header row, as
// `@halogenhq/core/import`, `src/table.ts`, a list's sort, groups and search, as `@halogenhq/core/table`,
// `src/sortable.ts`, how a list field's items are reordered, as `@halogenhq/core/sortable`, `src/stepper.ts`, a
// wizard's row of steps, as `@halogenhq/core/stepper`, `src/rows.ts`, how the keyboard moves along a table's rows, as
// `@halogenhq/core/rows`, `src/filters.ts`, a
// table's filters and their form, as `@halogenhq/core/filters`, `src/date-filter.ts`, a date filter's presets and
// range ends, as `@halogenhq/core/date-filter`, `src/query-builder.ts`, a table's query builder's rules, as
// `@halogenhq/core/query-builder`, `src/rich-content.ts`, the editors' mentions, custom blocks and Markdown images, as
// `@halogenhq/core/rich-content`, `src/heading.ts`, a resource page's heading as its resource sets it, as
// `@halogenhq/core/heading`, `src/record-modal.ts`, the URLs that open a simple resource's modal on its list, as
// `@halogenhq/core/record-modal`, `src/page-cards.ts`, the cards of a page's form or infolist, as
// `@halogenhq/core/page-cards`, `src/tenant-menu.ts`, the search of the tenant menu, as `@halogenhq/core/tenant-menu`,
// `src/number-input.ts`, how a number input reads and shows a number in the page's locale, as
// `@halogenhq/core/number-input`,
// `src/discussions/index.ts`, a page's discussion, its threads, mentions and unread messages, as
// `@halogenhq/core/discussions`, and `src/collaboration/index.ts`, how a collaborative field's document syncs, as
// `@halogenhq/core/collaboration`. Every renderer's panel bundle compiles core from its sources instead.
// The host provides Inertia, so that its code and the panel share one router, and installs the other dependencies
// beside the package.
const external = [...Object.keys(pkg.peerDependencies), ...Object.keys(pkg.dependencies)];

const outDir = fileURLToPath(new URL('./dist', import.meta.url));

// The `en` catalog, whose keys type `MessageKey`, ships in the package, where the declarations import it from.
const catalog = fileURLToPath(new URL('../../crates/halogen/resources/lang/en.json', import.meta.url));
const shippedCatalog = 'lang/en.json';

function shipCatalog(): Plugin {
    return {
        name: 'halogen:ship-catalog',
        generateBundle() {
            this.emitFile({ type: 'asset', fileName: shippedCatalog, source: readFileSync(catalog, 'utf8') });
        },
    };
}

export default defineConfig({
    publicDir: false,
    plugins: [
        shipCatalog(),
        dts({
            tsconfigPath: './tsconfig.json',
            entryRoot: 'src',
            include: ['src'],
            exclude: ['src/**/*.test.*'],
            beforeWriteFile: (filePath, content) => {
                const path = relative(dirname(filePath), resolve(outDir, shippedCatalog));
                return {
                    content: content.replace(
                        /(['"])(?:\.\.\/)+crates\/halogen\/resources\/lang\/en\.json\1/g,
                        `'${path.startsWith('.') ? path : `./${path}`}'`,
                    ),
                };
            },
        }),
    ],
    build: {
        outDir,
        emptyOutDir: true,
        lib: {
            entry: {
                index: 'src/index.ts',
                registry: 'src/registry.ts',
                upload: 'src/upload.ts',
                image: 'src/image.ts',
                chart: 'src/chart.ts',
                import: 'src/import.ts',
                table: 'src/table.ts',
                sortable: 'src/sortable.ts',
                stepper: 'src/stepper.ts',
                rows: 'src/rows.ts',
                filters: 'src/filters.ts',
                'date-filter': 'src/date-filter.ts',
                'query-builder': 'src/query-builder.ts',
                'rich-content': 'src/rich-content.ts',
                heading: 'src/heading.ts',
                'record-modal': 'src/record-modal.ts',
                'page-cards': 'src/page-cards.ts',
                'tenant-menu': 'src/tenant-menu.ts',
                'number-input': 'src/number-input.ts',
                discussions: 'src/discussions/index.ts',
                collaboration: 'src/collaboration/index.ts',
            },
            formats: ['es'],
        },
        rolldownOptions: {
            external: (id) => external.some((dependency) => id === dependency || id.startsWith(`${dependency}/`)),
        },
    },
});
