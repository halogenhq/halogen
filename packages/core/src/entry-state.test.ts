import { describe, expect, it } from 'vitest';
import type { EntryComponent } from './components';
import { entryOnRecord } from './entry-state';

const text: EntryComponent = { component: 'TextEntry', name: 'status', label: 'Status' };
const icon: EntryComponent = { component: 'IconEntry', name: 'status', label: 'Status' };
const own = (state: object) => ({ $entries: { status: state } });

describe('entryOnRecord', () => {
    it('leaves alone an entry that the record gives nothing', () => {
        expect(entryOnRecord(text, 'draft', { status: 'draft' })).toBe(text);
        expect(entryOnRecord(text, 'draft', { $entries: { title: { color: 'danger' } } })).toBe(text);
        expect(entryOnRecord(text, 'draft', undefined)).toBe(text);
    });

    it("puts the record's color and icon in place of those by value, and the icon of one value in its badge", () => {
        const colors = [{ value: 'draft', color: 'gray' as const }];
        const colored = { ...text, colors };
        expect(entryOnRecord(colored, 'draft', own({ color: 'danger' }))).toMatchObject({
            colors: [],
            color: 'danger',
        });
        expect(entryOnRecord(colored, 'draft', own({ icon: 'pin' }))).toMatchObject({ colors, icons: [], icon: 'pin' });
        const badge = { ...text, badge: true };
        expect(entryOnRecord(badge, 'draft', own({ icon: 'pin' }))).toMatchObject({
            icons: [{ value: 'draft', icon: 'pin' }],
        });
        const listed = entryOnRecord({ ...badge, separator: ',' }, 'draft, late', own({ icon: 'pin' }));
        expect(listed).toMatchObject({ icon: 'pin' });
        expect(listed).not.toHaveProperty('icons');
    });

    it('gives an icon entry its icon and its color for either value of a boolean, and for each item of a list', () => {
        const state = own({ icon: 'pin', color: 'info' });
        expect(entryOnRecord({ ...icon, boolean: true }, false, state)).toMatchObject({
            falseIcon: 'pin',
            falseColor: 'info',
        });
        expect(entryOnRecord(icon, ['a', 'b'], state)).toMatchObject({
            icons: [
                { value: 'a', icon: 'pin' },
                { value: 'b', icon: 'pin' },
            ],
        });
    });

    it('gives any entry its tooltip, and keeps the declared one without', () => {
        const color = { component: 'ColorEntry', name: 'status', label: 'Status', tooltip: 'As declared' } as const;
        expect(entryOnRecord(color, '#fff', own({ tooltip: 'Of the record' })).tooltip).toBe('Of the record');
        expect(entryOnRecord(text, 'draft', own({ color: 'info' })).tooltip).toBeUndefined();
        expect(entryOnRecord(color, '#fff', own({})).tooltip).toBe('As declared');
    });
});
