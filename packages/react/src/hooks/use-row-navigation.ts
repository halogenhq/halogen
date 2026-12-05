import { matchesShortcut } from '@ui-sdk/core/shortcuts';
import { useEffect, useState, useSyncExternalStore, type KeyboardEvent } from 'react';

/**
 * The keys that move along a table's rows, open one and select it, in UI SDK's shortcut syntax, several apart by
 * spaces, as the shortcut sheet lists them.
 */
export const ROW_KEYS = {
    previous: 'up',
    next: 'down',
    first: 'home',
    last: 'end',
    open: 'enter',
    select: 'space x',
} as const;

/** The tables on the page whose rows the keyboard moves along, which the shortcut sheet lists the keys of. */
let mounted = 0;
const listeners = new Set<() => void>();

function subscribe(listener: () => void) {
    listeners.add(listener);
    return () => listeners.delete(listener);
}

function publish(change: number) {
    mounted += change;
    for (const listener of listeners) listener();
}

/** Whether the page shows a table whose rows the keyboard moves along. */
export function useHasRowNavigation() {
    return useSyncExternalStore(
        subscribe,
        () => mounted > 0,
        () => false,
    );
}

type Options = {
    /** How many rows the table shows. */
    count: number;
    /** Selects the row or deselects it, when it can be selected. */
    onToggle: (index: number) => void;
};

/**
 * A table's rows as one tab stop, a roving tab index (WAI-ARIA APG): the row that last held the focus takes it, and ↑
 * and ↓ move it along the rows, Home and End to the first and the last. On the row itself, Enter follows its link and
 * Space selects it; `x` selects it from anywhere in the row. The keys run only while the focus is in the rows, so they
 * stay on with single-key shortcuts off (WCAG 2.1.4 exempts a key that only a focused component takes), and they leave
 * a field, which types them, and an open popup, which moves along its own items, alone. UI SDK's `matchesShortcut`
 * matches them, as its shortcuts do the panel's.
 */
export function useRowNavigation({ count, onToggle }: Options) {
    const [active, setActive] = useState(0);
    const current = Math.min(active, Math.max(count - 1, 0));

    useEffect(() => {
        publish(1);
        return () => publish(-1);
    }, []);

    const rowProps = (index: number) => ({
        tabIndex: index === current ? 0 : -1,
        'data-row-index': index,
        // A row takes the tab stop once anything in it has the focus, such as its checkbox after a click.
        onFocus: () => setActive(index),
    });

    const onKeyDown = (event: KeyboardEvent<HTMLTableSectionElement>) => {
        const target = event.target as Element;
        const row = target.closest<HTMLElement>('tr[data-row-index]');
        // UI SDK renders a row's popups, such as its action menu, in place, so their keys bubble up through the row.
        if (!row || event.defaultPrevented || target.closest('input, textarea, select, [contenteditable], [popover]')) {
            return;
        }
        const index = Number(row.dataset.rowIndex);
        const onRow = target === row;
        const move = (to: number) => {
            const next = row.parentElement?.querySelector<HTMLElement>(`tr[data-row-index="${to}"]`);
            if (!next) return;
            setActive(to);
            next.focus();
        };
        const keys: [string, boolean, () => void][] = [
            [ROW_KEYS.previous, true, () => move(index - 1)],
            [ROW_KEYS.next, true, () => move(index + 1)],
            [ROW_KEYS.first, onRow, () => move(0)],
            [ROW_KEYS.last, onRow, () => move(count - 1)],
            [ROW_KEYS.open, onRow, () => row.querySelector<HTMLElement>('a[href]')?.click()],
            // Of the select keys, Space only on the row, since a button or a checkbox in it takes Space.
            ['space', onRow, () => onToggle(index)],
            ['x', true, () => onToggle(index)],
        ];
        const pressed = keys.find(([shortcut, when]) => when && matchesShortcut(event.nativeEvent, shortcut));
        if (!pressed) return;
        event.preventDefault();
        pressed[2]();
    };

    return { rowProps, onKeyDown };
}
