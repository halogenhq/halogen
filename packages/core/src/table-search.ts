import type { Translator } from './i18n';
import type { Table } from './contract.gen';

/** How long, in milliseconds, a search input waits after the last keystroke when its table sets no debounce. */
export const SEARCH_DEBOUNCE = 500;

/**
 * The table's search placeholder: its own, or else one that names what the search looks in, as "Search Title, Author
 * or Slug" in `locale`, or else the catalog's "Search". What it looks in is the table's `searchLabels` when the server
 * sends them, or else the columns marked searchable.
 */
export function searchPlaceholder(table: Table, t: Translator, locale: string): string {
    if (table.searchPlaceholder) return table.searchPlaceholder;
    const labels =
        table.searchLabels ?? table.columns.filter((column) => column.searchable).map((column) => column.label);
    if (!labels.length) return t('table.search');
    const columns = new Intl.ListFormat(locale, { type: 'disjunction' }).format(labels);
    return t('table.search_in', { columns });
}

/** How long the table's search input waits after the last keystroke before it searches, in milliseconds. */
export function searchDebounce(table: Table): number {
    return table.searchDebounce ?? SEARCH_DEBOUNCE;
}
