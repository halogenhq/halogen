import type { Translator } from './i18n';
import type { Table } from './contract.gen';

// In milliseconds after the last keystroke, when the table sets no debounce.
export const SEARCH_DEBOUNCE = 500;

// More would be cut off in the field.
const NAMED_COLUMNS = 2;

// Without a placeholder of the table's own, names what the search looks in, as "Search by Title or Author", while that is
// two columns at most: the table's `searchLabels` when the server sends them, or else its searchable columns.
export function searchPlaceholder(table: Table, t: Translator, locale: string): string {
    if (table.searchPlaceholder) return table.searchPlaceholder;
    const labels =
        table.searchLabels ?? table.columns.filter((column) => column.searchable).map((column) => column.label);
    if (!labels.length || labels.length > NAMED_COLUMNS) return t('table.search');
    const columns = new Intl.ListFormat(locale, { type: 'disjunction' }).format(labels);
    return t('table.search_in', { columns });
}

// In milliseconds.
export function searchDebounce(table: Table): number {
    return table.searchDebounce ?? SEARCH_DEBOUNCE;
}
