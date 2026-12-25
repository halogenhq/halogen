// In root ems: seven days share it, and a day of less than 5 has no room for a time and a title.
const MONTH_WIDTH = 40;

// Whether the calendar has no room for a month's events, and whether it opened so: it keeps its view as its room changes
// under the user.
export type MonthRoom = { opensNarrow: boolean; isNarrow: boolean };

// Until the calendar has measured itself.
export const WIDE_MONTH: MonthRoom = { opensNarrow: false, isNarrow: false };

// Measures the calendar's `frame` at once and as its width changes. `show` takes each room other than the last, the
// first other than `WIDE_MONTH`. Returns how to stop.
export function watchMonthRoom(frame: HTMLElement, show: (room: MonthRoom) => void): () => void {
    const rem = Number.parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
    const measure = () => frame.clientWidth > 0 && frame.clientWidth < MONTH_WIDTH * rem;
    const opensNarrow = measure();
    let wasNarrow = opensNarrow;
    if (opensNarrow) show({ opensNarrow, isNarrow: opensNarrow });
    const observer = new ResizeObserver(() => {
        const isNarrow = measure();
        if (isNarrow === wasNarrow) return;
        wasNarrow = isNarrow;
        show({ opensNarrow, isNarrow });
    });
    observer.observe(frame);
    return () => observer.disconnect();
}

// Gives the focus back to the event that `isHeld` finds in `grid`, once the calendar has drawn it anew and the page has
// dropped the focus. The calendar measures a new element before it shows it, so the focus waits for that. Returns how to
// stop.
export function refocusEvent(grid: HTMLElement, isHeld: (event: HTMLElement) => boolean): () => void {
    let frame = 0;
    const refocus = (frames: number) => {
        if (document.activeElement !== document.body || frames === 0) return;
        [...grid.querySelectorAll<HTMLElement>('[data-event]')].find(isHeld)?.focus();
        frame = requestAnimationFrame(() => refocus(frames - 1));
    };
    frame = requestAnimationFrame(() => refocus(10));
    return () => cancelAnimationFrame(frame);
}

// Makes the box that scrolls a view's hours a tab stop: without an event to focus, the keyboard has nothing else to
// scroll them with.
export function focusableHours(view: HTMLElement) {
    for (const hours of view.querySelectorAll<HTMLElement>('div')) {
        if (getComputedStyle(hours).overflowY !== 'auto') continue;
        hours.tabIndex = 0;
        // The table's rows may not sit in a focusable element that is no part of the table.
        hours.closest('[role="rowgroup"]')?.setAttribute('role', 'none');
        hours.setAttribute('role', 'rowgroup');
        hours.classList.add('focus-visible:outline-2', 'focus-visible:-outline-offset-2', 'focus-visible:outline-ring');
    }
}
