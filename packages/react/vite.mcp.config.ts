import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { fileURLToPath } from 'node:url';
import { defaultClientConditions, defineConfig } from 'vite';
import { viteSingleFile } from 'vite-plugin-singlefile';

const path = (file: string) => fileURLToPath(new URL(file, import.meta.url));

// What a card never has: the server sends it no chart, form, file or action, and a table that neither pages nor filters.
const notDrawn = [
    'components/(?:account-deletion|ai-access|devices|multi-factor-authentication|peek-card|record-neighbours)',
    'components/actions/(?:action-chunks|discard-dialog|page-header-actions)',
    'components/discussions/discussion-button',
    'components/entries/code-entry',
    'components/fields/sortable',
    'components/files/file-viewer',
    'components/filters/(?:filter-combobox|filters-popup|form-filter|promoted-filters|query-builder|quick-filter|table-filters)',
    'components/form/(?:form-chunks|locale-switcher)',
    'components/relation-managers/.+',
    'components/shell/shortcut-sheet',
    'components/table/(?:client-data-table|saved-views-menu|tab-counts)',
    'components/table/data-table-(?:board|bulk-bar|calendar|display|expansion|live|planner|polling|reorder|tabs|tree-reorder)',
    'components/widgets/(?:chart|chart-drawing|dashboard-layout|table|widget-select)',
];

// `dist/mcp/screen.html`, the card that the panel's MCP server gives an AI client: one document with its scripts and
// styles in it, since the client's sandbox lets it load nothing.
export default defineConfig({
    root: path('./mcp'),
    publicDir: false,
    plugins: [react(), tailwindcss(), viteSingleFile()],
    resolve: {
        alias: [
            { find: new RegExp(`^@/(?:${notDrawn.join('|')})$`), replacement: path('./mcp/not-drawn.ts') },
            { find: '@/components/columns/editable-cell', replacement: path('./mcp/editable-cell.tsx') },
            { find: '@/components/phone-number', replacement: path('./mcp/phone-number.tsx') },
            { find: '@/components/record-view', replacement: path('./mcp/record-view.tsx') },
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
