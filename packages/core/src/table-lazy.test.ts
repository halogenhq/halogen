import { describe, expect, it } from 'vitest';
import type { Column, Records } from './contract.gen';
import { awaitingLazyStates, awaitsLazyState, isLazyColumn, withLazyStates } from './table-lazy';

const base = { sortable: false, searchable: false, toggleable: false };
const title = { ...base, component: 'TextColumn', name: 'title', label: 'Title' } as Column;
const views = { ...base, component: 'TextColumn', name: 'views', label: 'Views', lazy: true } as Column;

const page = {
    data: [
        { id: 1, title: 'Release notes' },
        { id: 2, title: 'Rust 2026' },
    ],
} as unknown as Records;

describe('lazy column states', () => {
    it("are a lazy text column's alone", () => {
        expect(isLazyColumn(views)).toBe(true);
        expect(isLazyColumn(title)).toBe(false);
        expect(isLazyColumn({ ...views, component: 'IconColumn' } as Column)).toBe(false);
    });

    it('wait until the row holds a value, null included', () => {
        expect(awaitsLazyState({ name: 'views', lazy: true }, { id: 1 })).toBe(true);
        expect(awaitsLazyState({ name: 'views', lazy: true }, { id: 1, views: null })).toBe(false);
        expect(awaitsLazyState({ name: 'title' }, { id: 1 })).toBe(false);
    });

    it('fill the rows that the page holds values for, and leave the others waiting', () => {
        const filled = withLazyStates(page, { '1': { views: 1280 } }, 'id');
        expect(filled.data).toEqual([
            { id: 1, title: 'Release notes', views: 1280 },
            { id: 2, title: 'Rust 2026' },
        ]);
        expect(awaitingLazyStates([title, views], filled.data, 'id')).toEqual(['2']);
        expect(awaitingLazyStates([title], page.data, 'id')).toEqual([]);
        expect(withLazyStates(page, null, 'id')).toBe(page);
    });
});
