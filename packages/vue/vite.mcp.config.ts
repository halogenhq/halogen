import tailwindcss from '@tailwindcss/vite';
import vue from '@vitejs/plugin-vue';
import { fileURLToPath } from 'node:url';
import { defaultClientConditions, defineConfig } from 'vite';
import { viteSingleFile } from 'vite-plugin-singlefile';

const path = (file: string) => fileURLToPath(new URL(file, import.meta.url));

// What a card never has: the server sends it no chart, form, file or action, and a table that neither pages nor filters.
const notDrawn = [
    '(?:peek-card|record-neighbours)',
    'actions/(?:action-chunks|discard-dialog)',
    'entries/code-entry',
    'fields/(?:option-form|sortable/sortable-instructions|table-select)',
    'files/file-viewer',
    'filters/(?:date-filter|filter-popover|filters-(?:dialog|dropdown|popup)|promoted-filters|quick-filter)',
    'filters/(?:filter-combobox/filter-combobox|form-filter/form-filter|query-builder/query-builder|table-filters/filters-panel)',
    'form/(?:conflict-dialog|content-locale-switcher|form-chunks|locale-switcher|suggestions/field-suggestion)',
    'table/(?:client-data-table|list-layout-switch|(?:saved-views-menu|tab-counts)/.+)',
    'table/data-table-(?:board|bulk-bar|calendar|display|expansion|live|planner|polling|reorder|tabs|tree-reorder)(?:/.+)?',
    'widgets/(?:chart|dashboard-layout)/.+',
];

// `dist/mcp/screen.html`, the card that the panel's MCP server gives an AI client: one document with its scripts and
// styles in it, since the client's sandbox lets it load nothing.
export default defineConfig({
    root: path('./mcp'),
    publicDir: false,
    plugins: [vue(), tailwindcss(), viteSingleFile()],
    resolve: {
        alias: [
            {
                find: new RegExp(`^@/components/(?:${notDrawn.join('|')})(?:\\.vue)?$`),
                replacement: path('./mcp/not-drawn.ts'),
            },
            { find: '@/components/columns/editable-cell.vue', replacement: path('./mcp/editable-cell.vue') },
            { find: '@/components/phone-number.vue', replacement: path('./mcp/phone-number.vue') },
            { find: '@/components/record-view.vue', replacement: path('./mcp/record-view.vue') },
            { find: '@/lib/page-chunks', replacement: path('./mcp/page-chunks.ts') },
            { find: '@', replacement: path('./src') },
            { find: /^cn$/, replacement: path('./src/lib/cn.ts') },
        ],
        conditions: ['@halogenhq/source', ...defaultClientConditions],
    },
    build: {
        outDir: path('./dist/mcp'),
        emptyOutDir: true,
        rolldownOptions: { input: path('./mcp/screen.html') },
    },
});
