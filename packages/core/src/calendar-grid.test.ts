// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { focusableHours, refocusEvent, watchMonthRoom } from './calendar-grid';

let resize = () => {};
const disconnect = vi.fn();

beforeEach(() => {
    vi.useFakeTimers();
    vi.stubGlobal(
        'ResizeObserver',
        class {
            constructor(run: () => void) {
                resize = run;
            }
            observe() {}
            disconnect = disconnect;
        },
    );
});

afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
    document.body.replaceChildren();
});

describe("a calendar's grid", () => {
    it('keeps whether it opened narrow as its room changes', () => {
        const frame = document.createElement('div');
        const width = vi.spyOn(frame, 'clientWidth', 'get').mockReturnValue(366);
        const show = vi.fn();
        const stop = watchMonthRoom(frame, show);
        expect(show).toHaveBeenLastCalledWith({ opensNarrow: true, isNarrow: true });
        resize();
        expect(show).toHaveBeenCalledOnce();
        width.mockReturnValue(1100);
        resize();
        expect(show).toHaveBeenLastCalledWith({ opensNarrow: true, isNarrow: false });
        stop();
        expect(disconnect).toHaveBeenCalledOnce();
    });

    it('shows nothing for a grid that opens wide, or that has no width yet', () => {
        const show = vi.fn();
        const frame = document.createElement('div');
        watchMonthRoom(frame, show);
        vi.spyOn(frame, 'clientWidth', 'get').mockReturnValue(1100);
        watchMonthRoom(frame, show);
        expect(show).not.toHaveBeenCalled();
    });

    it('gives the focus to the event drawn anew, unless the user moved it', () => {
        document.body.innerHTML = '<main><a data-event tabindex="0"></a><a data-event tabindex="0" id="b"></a></main>';
        const grid = document.querySelector('main')!;
        const stop = refocusEvent(grid, (event) => event.id === 'b');
        vi.advanceTimersByTime(20);
        expect(document.activeElement?.id).toBe('b');
        stop();
        (document.activeElement as HTMLElement).blur();
        refocusEvent(grid, (event) => event.id === 'b')();
        vi.advanceTimersByTime(20);
        expect(document.activeElement).toBe(document.body);
    });

    it('makes the box that scrolls the hours a tab stop of the table', () => {
        document.body.innerHTML =
            '<div role="rowgroup" id="group"><div id="hours" style="overflow-y: auto"></div></div><div id="other"></div>';
        focusableHours(document.body);
        const hours = document.querySelector<HTMLElement>('#hours')!;
        expect([hours.tabIndex, hours.getAttribute('role')]).toEqual([0, 'rowgroup']);
        expect(document.querySelector('#group')!.getAttribute('role')).toBe('none');
        expect(document.querySelector('#other')!.hasAttribute('tabindex')).toBe(false);
    });
});
