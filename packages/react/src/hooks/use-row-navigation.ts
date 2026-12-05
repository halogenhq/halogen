import { useEffect, useState, useSyncExternalStore, type KeyboardEvent } from 'react';
import { createKeybindingsHandler } from 'tinykeys';

/** The keys that move along a table's rows, open one and select it, as the shortcut sheet lists them. */
export const ROW_KEYS = {
    previous: 'arrowup',
    next: 'arrowdown',
    open: 'enter',
    select: ['space', 'x'],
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
 * a field, which types them, alone. tinykeys matches the keys, as it does the panel's shortcuts.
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
        const row = (event.target as Element).closest<HTMLElement>('tr[data-row-index]');
        if (!row || (event.target as Element).closest('input, textarea, select, [contenteditable]')) return;
        const index = Number(row.dataset.rowIndex);
        const onRow = event.target === row;
        const move = (to: number) => {
            const target = row.parentElement?.querySelector<HTMLElement>(`tr[data-row-index="${to}"]`);
            if (!target) return;
            setActive(to);
            target.focus();
        };
        const handle =
            (run: () => void, when = true) =>
            (keyboard: globalThis.KeyboardEvent) => {
                if (!when) return;
                keyboard.preventDefault();
                run();
            };
        createKeybindingsHandler({
            ArrowUp: handle(() => move(index - 1)),
            ArrowDown: handle(() => move(index + 1)),
            Home: handle(() => move(0), onRow),
            End: handle(() => move(count - 1), onRow),
            Enter: handle(() => row.querySelector<HTMLElement>('a[href]')?.click(), onRow),
            Space: handle(() => onToggle(index), onRow),
            x: handle(() => onToggle(index)),
        })(event.nativeEvent);
    };

    return { rowProps, onKeyDown };
}
