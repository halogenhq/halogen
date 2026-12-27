import { describe, expect, it } from 'vitest';
import type { Column, Records } from './contract.gen';
import { awaitingLazyStates, awaitsLazyState, withAskedLazyStates, withLazyStates } from './table-lazy';

const base = { sortable: false, searchable: false, toggleable: false };
const title = { ...base, component: 'TextColumn', name: 'title', label: 'Title' } as Column;
const views = { ...base, component: 'TextColumn', name: 'views', label: 'Views', lazy: true } as Column;
const attendance = {
    ...base,
    component: 'Attendance',
    custom: 'column',
    props: {},
    name: 'attendance',
    label: 'Attendance',
    lazy: true,
} as Column;

const page = {
    data: [
        { id: 1, title: 'Release notes' },
        { id: 2, title: 'Rust 2026' },
    ],
} as unknown as Records;

describe('lazy column states', () => {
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
        expect(awaitingLazyStates([title, attendance], filled.data, 'id')).toEqual(['1', '2']);
        const counted = withLazyStates(page, { '1': { attendance: [12] }, '2': { attendance: [] } }, 'id');
        expect(awaitingLazyStates([title, attendance], counted.data, 'id')).toEqual([]);
        expect(withLazyStates(page, null, 'id')).toBe(page);
    });

    it('belong to the record that their row held as they were asked for', () => {
        const asked = withAskedLazyStates(new Map(), page.data, ['1'], 'id');
        const states = { '1': { views: 1280 }, '2': { views: 40 } };
        expect(withLazyStates(page, states, 'id', asked).data).toEqual([
            { id: 1, title: 'Release notes', views: 1280 },
            { id: 2, title: 'Rust 2026' },
        ]);
        // A refresh brings the rows anew, whose values the page asks for again.
        const refreshed = { ...page, data: page.data.map((record) => ({ ...record })) } as Records;
        expect(awaitingLazyStates([views], withLazyStates(refreshed, states, 'id', asked).data, 'id')).toEqual([
            '1',
            '2',
        ]);
        const again = withAskedLazyStates(asked, refreshed.data, ['1', '2'], 'id');
        expect(withLazyStates(refreshed, states, 'id', again).data.map((record) => record.views)).toEqual([1280, 40]);
    });

    it('fill the rows that a list appends as their own answer comes', () => {
        const first = withAskedLazyStates(new Map(), page.data, ['1', '2'], 'id');
        const appended = { ...page, data: [...page.data, { id: 3, title: 'Async traits' }] } as Records;
        const states = { '1': { views: 1280 }, '2': { views: 40 } };
        expect(awaitingLazyStates([views], withLazyStates(appended, states, 'id', first).data, 'id')).toEqual(['3']);
        const both = withAskedLazyStates(first, appended.data, ['3'], 'id');
        expect(
            withLazyStates(appended, { ...states, '3': { views: 7 } }, 'id', both).data.map((record) => record.views),
        ).toEqual([1280, 40, 7]);
    });
});
