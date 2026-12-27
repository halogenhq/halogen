import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import {
    defaultLayout,
    orderedColumns,
    readLayout,
    sameLayout,
    withMoved,
    withOrder,
    withPinned,
    withVisibility,
    withWidth,
    writeLayout,
} from './table-layout';
import type { Column, TextColumn } from './contract.gen';

const column = (name: string, props: Partial<TextColumn> = {}): Column => ({
    component: 'TextColumn',
    name,
    label: name,
    sortable: false,
    searchable: false,
    toggleable: true,
    ...props,
});

const columns = [
    column('title'),
    column('status', { toggledHiddenByDefault: true }),
    column('id', { toggleable: false }),
];
const KEY = 'halogen:layout:7:/admin/posts';

describe('the stored table layout', () => {
    let stored: Map<string, string>;
    beforeEach(() => {
        stored = new Map();
        vi.stubGlobal('localStorage', {
            getItem: (key: string) => stored.get(key) ?? null,
            setItem: (key: string, value: string) => void stored.set(key, value),
        });
    });
    afterEach(() => vi.unstubAllGlobals());

    it('starts from the schema, with the columns it hides hidden and its density', () => {
        expect(readLayout(KEY, columns)).toEqual(defaultLayout(columns));
        expect(defaultLayout(columns).columnVisibility).toEqual({ status: false });
        expect(defaultLayout(columns).density).toBe('compact');
        expect(readLayout(KEY, columns, 'comfortable').density).toBe('comfortable');
    });

    it('keeps what the viewer chose alone, so that a table that names a hidden column shows it', () => {
        const named = [column('title'), column('status')];
        writeLayout(KEY, columns, defaultLayout(columns));
        expect(readLayout(KEY, named).columnVisibility).toEqual({});
        writeLayout(KEY, named, withVisibility(defaultLayout(named), 'status', false));
        expect(readLayout(KEY, named).columnVisibility).toEqual({ status: false });
    });

    it('survives a reload', () => {
        const layout = {
            columnVisibility: { title: false, status: true },
            columnOrder: ['status', 'title', 'id'],
            pinned: ['title'],
            columnSizing: { title: 320 },
            density: 'comfortable' as const,
        };
        writeLayout(KEY, columns, layout);
        expect(readLayout(KEY, columns)).toEqual(layout);
    });

    it("drops the columns that the resource no longer has, and anything it doesn't know", () => {
        stored.set(
            KEY,
            JSON.stringify({
                columnVisibility: { title: false, removed: false, id: false },
                columnOrder: ['removed', 'status', 'status', 7, 'title'],
                pinned: ['removed', 'title'],
                columnSizing: { removed: 200, title: 99999, status: 'wide', id: 10 },
                density: 'spacious',
                theme: 'dark',
            }),
        );
        expect(readLayout(KEY, columns)).toEqual({
            // `id` can't be hidden, so the stored choice is dropped.
            columnVisibility: { title: false, status: false },
            columnOrder: ['status', 'title'],
            pinned: ['title'],
            columnSizing: { title: 960, id: 48 },
            density: 'compact',
        });
    });

    it("ignores what isn't a layout", () => {
        for (const value of ['not json', '[1, 2]', '"posts"', 'null', '{"columnOrder": "title"}']) {
            stored.set(KEY, value);
            expect(readLayout(KEY, columns), value).toEqual(defaultLayout(columns));
        }
    });
});

describe("a draft of the viewer's layout", () => {
    const names = columns.map((column) => column.name);

    it('pins a column at the start with the width it renders at, and moves it among the pinned ones', () => {
        const pinned = withPinned(defaultLayout(columns), 'status', true, 151.6);
        expect(pinned.pinned).toEqual(['status']);
        expect(pinned.columnSizing).toEqual({ status: 152 });
        expect(orderedColumns(pinned, names)[0]).toBe('status');
        const both = withPinned(pinned, 'id', true);
        expect(withMoved(both, names, 'id', -1).pinned).toEqual(['id', 'status']);
        expect(withPinned(both, 'status', false).pinned).toEqual(['id']);
    });

    it('moves a column among the unpinned ones, and leaves one at an end where it is', () => {
        const moved = withMoved(defaultLayout(columns), names, 'title', 1);
        expect(orderedColumns(moved, names)).toEqual([names[1], 'title', ...names.slice(2)]);
        expect(withMoved(defaultLayout(columns), names, 'title', -1).columnOrder).toEqual(names);
    });

    it('moves a column past one that the table keeps in place, which is never its neighbour', () => {
        const kept = { ...defaultLayout(columns), columnOrder: names };
        const movable = names.filter((name) => name !== names[1]);
        const moved = withMoved(kept, movable, names[2], -1);
        expect(moved.columnOrder).toEqual([names[2], names[1], names[0], ...names.slice(3)]);
    });

    it('takes a drag’s order, which keeps the pinned columns first', () => {
        const pinned = withPinned(defaultLayout(columns), 'id', true);
        const dragged = withOrder(pinned, ['status', 'id', 'title']);
        expect(orderedColumns(dragged, names)).toEqual(['id', 'status', 'title']);
        expect(dragged.pinned).toEqual(['id']);
    });

    it('tells two layouts that show the columns alike, however they are written', () => {
        const layout = defaultLayout(columns);
        const written = {
            ...layout,
            columnOrder: [...names, 'dropped'],
            columnVisibility: { ...layout.columnVisibility, title: true },
        };
        expect(sameLayout(layout, written, columns)).toBe(true);
        expect(sameLayout(layout, withVisibility(layout, 'title', false), columns)).toBe(false);
        expect(sameLayout(layout, withMoved(layout, names, 'title', 1), columns)).toBe(false);
    });

    it('shows or hides a column, and gives it a width within the bounds or its own again', () => {
        expect(withVisibility(defaultLayout(columns), 'title', false).columnVisibility.title).toBe(false);
        const wide = withWidth(defaultLayout(columns), 'title', 5000);
        expect(wide.columnSizing.title).toBe(960);
        expect(withWidth(wide, 'title', undefined).columnSizing).toEqual({});
    });
});
