import { describe, expect, it } from 'vitest';
import { translator } from './i18n';
import { inOrder, sortableMessage } from './sortable';

describe('sortableMessage', () => {
    it("says each step of a move in the panel's words", () => {
        const say = sortableMessage(
            translator({
                translations: {
                    'forms.fields.sortable.grab': 'Picked up :label, :position of :total.',
                    'forms.fields.sortable.drop': 'Dropped :label at :position of :total.',
                },
            }),
        );
        const step = { key: 'b', label: 'Keynote', count: 1, position: 1, total: 3 };
        expect(say({ ...step, type: 'grab' })).toBe('Picked up Keynote, 1 of 3.');
        expect(say({ ...step, type: 'drop' })).toBe('Dropped Keynote at 1 of 3.');
    });
});

describe('inOrder', () => {
    it("puts a list's items in the order of their keys, and leaves out keys it doesn't hold", () => {
        expect(inOrder(['Doors', 'Keynote', 'Lunch'], ['a', 'b', 'c'], ['b', 'a', 'z', 'c'])).toEqual([
            'Keynote',
            'Doors',
            'Lunch',
        ]);
    });
});
