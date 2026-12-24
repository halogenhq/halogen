import { describe, expect, it } from 'vitest';
import { fitted, niceTicks, shownTicks } from './chart-scale';

describe('the scale', () => {
    it('has even ticks around zero', () => {
        expect(niceTicks([0, 5], 3, true)).toEqual([0, 3, 6]);
        expect(niceTicks([0, 0], 2, true)).toEqual([0, 1]);
        expect(niceTicks([-3, 4], 3, true)).toEqual([-4, 0, 4]);
        expect(niceTicks([-3, 1], 2, true)).toEqual([-3, 0, 3]);
        expect(niceTicks([0, 0.7], 5, false)).toEqual([0, 0.2, 0.4, 0.6, 0.8]);
    });

    it('keeps the last label, moved in from the edge, and leaves out those that it would touch', () => {
        const ticks = [0, 50, 100].map((at) => ({ value: at, text: '', at }));
        const room = { length: 100, gap: 10, sizeOf: () => 40 };
        expect(shownTicks(ticks, room).map(({ at }) => at)).toEqual([80]);
        expect(shownTicks(ticks, { ...room, sizeOf: () => 20 }).map(({ at }) => at)).toEqual([50, 90]);
    });

    it('cuts a long label with an ellipsis', () => {
        expect(fitted('Subscribers', 5, (text) => text.length)).toBe('Subs…');
    });
});
