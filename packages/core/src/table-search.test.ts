import { describe, expect, it } from 'vitest';
import type { MessageKey } from './i18n';
import type { Table } from './contract.gen';
import { SEARCH_DEBOUNCE, searchDebounce, searchPlaceholder } from './table-search';

const t = (key: MessageKey, replacements: Record<string, string | number> = {}) =>
    `${key}${Object.entries(replacements)
        .map(([name, value]) => ` ${name}=${value}`)
        .join('')}`;

const table = { columns: [], filters: [], recordActions: [] } as unknown as Table;

describe('table search', () => {
    it("names the searched columns as one list of the locale's", () => {
        expect(searchPlaceholder({ ...table, searchLabels: ['Title', 'Author'] }, t, 'en')).toBe(
            'table.search_in columns=Title or Author',
        );
        expect(searchPlaceholder({ ...table, searchLabels: ['Email'] }, t, 'en')).toBe('table.search_in columns=Email');
    });

    it('names the columns marked searchable when the server sends no labels, and none for a method', () => {
        const columns = [
            {
                component: 'TextColumn',
                name: 'title',
                label: 'Title',
                sortable: false,
                searchable: true,
                toggleable: false,
            },
            {
                component: 'TextColumn',
                name: 'status',
                label: 'Status',
                sortable: false,
                searchable: false,
                toggleable: false,
            },
        ];
        expect(searchPlaceholder({ ...table, columns }, t, 'en')).toBe('table.search_in columns=Title');
        expect(searchPlaceholder({ ...table, columns, searchLabels: [] }, t, 'en')).toBe('table.search');
    });

    it('says Search alone over three columns, whose names the field would cut', () => {
        expect(searchPlaceholder({ ...table, searchLabels: ['Title', 'Author', 'Slug'] }, t, 'en')).toBe(
            'table.search',
        );
    });

    it("prefers the table's own placeholder, and says Search with no column to name", () => {
        const own = { ...table, searchLabels: ['Title'], searchPlaceholder: 'Search title or ID' };
        expect(searchPlaceholder(own, t, 'en')).toBe('Search title or ID');
        expect(searchPlaceholder(table, t, 'en')).toBe('table.search');
    });

    it("waits the table's debounce, or half a second", () => {
        expect(searchDebounce(table)).toBe(SEARCH_DEBOUNCE);
        expect(searchDebounce({ ...table, searchDebounce: 200 })).toBe(200);
    });
});
