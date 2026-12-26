// @vitest-environment jsdom
import { describe, expect, it, vi } from 'vitest';
import { fitActions, fittingCount, takenWidth } from './fit';

describe('fittingCount', () => {
    it('keeps every control that fits, and reserves the "More" button only when some do not', () => {
        expect(fittingCount([40, 40, 40], 140, 8, 32)).toBe(3);
        expect(fittingCount([40, 40, 40], 120, 8, 32)).toBe(1);
        expect(fittingCount([40, 40, 40], 30, 8, 32)).toBe(0);
        expect(fittingCount([], 0, 8, 32)).toBe(0);
        expect(fittingCount([40, 40, 40], 88, 8, 0)).toBe(2);
        expect(fittingCount([40, 40, 40], 87, 8, 0)).toBe(1);
        expect(fittingCount([72.4], 72, 8, 32)).toBe(1);
        expect(takenWidth([80, 90], 300, 8, 36, false), 'all of them, without a menu').toBe(178);
        expect(takenWidth([80, 90, 100], 220, 8, 36, false), 'one and the menu').toBe(124);
        expect(takenWidth([80, 90], 60, 8, 36, true), 'the menu alone').toBe(36);
        expect(takenWidth([], 300, 8, 36, false)).toBe(0);
    });
});

describe('fitActions', () => {
    it('keeps the main action to the part of the line that the title leaves, beside a menu', () => {
        document.body.innerHTML =
            '<div><h1></h1><div><div><i data-toolbar-more></i><b data-toolbar-primary></b></div></div></div>';
        const row = document.body.firstElementChild as HTMLElement;
        const cell = row.lastElementChild as HTMLElement;
        const toolbar = cell.firstElementChild as HTMLElement;
        vi.spyOn(row, 'clientWidth', 'get').mockReturnValue(600);
        vi.spyOn(toolbar.lastElementChild!, 'getBoundingClientRect').mockReturnValue({ width: 500 } as DOMRect);
        fitActions(cell, toolbar, (room) => takenWidth([], room - 508, 8, 36, true) + 508);
        expect(row.style.getPropertyValue('--primary-width')).toBe('376px');
    });
});
