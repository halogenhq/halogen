import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { defaultLayout, readLayout, writeLayout } from '@/lib/table-layout';
import type { Column } from '@/types';

const column = (name: string, props: Partial<Column> = {}): Column => ({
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
const KEY = 'halogen:layout:/admin/posts';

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

    it('starts from the schema, with the columns it hides hidden', () => {
        expect(readLayout(KEY, columns)).toEqual(defaultLayout(columns));
        expect(defaultLayout(columns).columnVisibility).toEqual({ status: false });
    });

    it('survives a reload', () => {
        const layout = {
            columnVisibility: { title: false, status: true },
            columnOrder: ['status', 'title', 'id'],
            pinned: ['title'],
            columnSizing: { title: 320 },
            density: 'comfortable' as const,
        };
        writeLayout(KEY, layout);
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

    it('works without storage, as in a private window', () => {
        vi.stubGlobal('localStorage', {
            getItem: () => {
                throw new Error('SecurityError');
            },
            setItem: () => {
                throw new Error('QuotaExceededError');
            },
        });
        expect(readLayout(KEY, columns)).toEqual(defaultLayout(columns));
        expect(() => writeLayout(KEY, defaultLayout(columns))).not.toThrow();
    });
});
