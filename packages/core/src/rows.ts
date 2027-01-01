/** @module @internal */

// `@halogenhq/core/rows`: how the keyboard moves along a table's rows, on UI SDK's `createRovingFocus` and
// `createFocusRecovery`, with the keys that a board's cards share. Only the table's chunks and the shortcut sheet import
// it, so the shell leaves it out.

import { createFocusRecovery, createRovingFocus, definePrimitive, isRTL } from '@ui-sdk/core';
import { matchesShortcut } from '@ui-sdk/core/shortcuts';

// In UI SDK's shortcut syntax, several apart by spaces, as the shortcut sheet lists them.
export const ROW_KEYS = {
    previous: 'up',
    next: 'down',
    first: 'home',
    last: 'end',
    open: 'enter',
    select: 'space x',
} as const;

// In a cell's text input, which saves and goes to the row below or above.
export const CELL_KEYS = 'enter shift+enter';

// The keys of a tree's rows beside `ROW_KEYS`, which swap right to left.
export const TREE_KEYS = { open: 'right', close: 'left' } as const;

// The arrows follow the screen, so a column to the left is on the left in every language.
export const CARD_KEYS = { ...ROW_KEYS, left: 'left', right: 'right' } as const;

// Presses the link as a mouse does: one that prefetches on the press follows the release, and ignores a click alone.
function follow(link: HTMLElement | null) {
    for (const type of ['mousedown', 'mouseup', 'click']) {
        link?.dispatchEvent(new MouseEvent(type, { bubbles: true, cancelable: true }));
    }
}

// Runs `key` where it selects or opens the record of `el`, a row or a card, and says whether `el` may move the focus
// with it. The keys leave a field and an open popup alone: UI SDK renders a cell's popups, such as a select's list, in
// place, so their keys bubble up. Home and End move only from `el` itself, since a control in it may take them.
export function recordKeydown(event: KeyboardEvent, el: HTMLElement, arrows: string, toggle?: () => void): boolean {
    const target = event.target as Element;
    if (event.defaultPrevented || target.closest('input, textarea, select, [contenteditable], [popover]')) return false;
    const onRecord = target === el;
    const selects = matchesShortcut(event, 'x') || (onRecord && matchesShortcut(event, 'space'));
    if (selects || (onRecord && matchesShortcut(event, ROW_KEYS.open))) {
        event.preventDefault();
        if (selects) toggle?.();
        else follow(el.querySelector<HTMLElement>('a[href]'));
        return false;
    }
    return onRecord || matchesShortcut(event, arrows);
}

export type RowsOptions = {
    // Selects or deselects the row, when it can be selected.
    onRowToggle?: (key: string) => void;
    // Opens or closes the branch that a tree's row holds.
    onBranchToggle?: (key: string, open: boolean) => void;
};

type RowsState = { focused: string | null };

type RowProps = {
    // The key of the row's record.
    value: string;
    // A row that leaves with the focus hands it to the row that takes its index, or to the last.
    index: number;
};

// The rows are one tab stop, the row that last held the focus.
export const rows = definePrimitive({
    name: 'rows',
    options: { onRowToggle: 'callback', onBranchToggle: 'callback' },
    state: (_options: RowsOptions): RowsState => ({ focused: null }),
    api: (context) => {
        const roving = createRovingFocus<RowsState, RowProps>(context, { slot: 'row', key: 'focused' });
        return {
            roving,
            recovery: createFocusRecovery<RowProps>({
                fallback: (lost) => {
                    const left = roving.items();
                    return (left[lost.props.index] ?? left.at(-1))?.el;
                },
            }),
            keydown: (event: KeyboardEvent, row: HTMLElement, key: string) => {
                const arrows = `${ROW_KEYS.previous} ${ROW_KEYS.next}`;
                const { onBranchToggle } = context.options();
                const [open, close] = isRTL(row)
                    ? [TREE_KEYS.close, TREE_KEYS.open]
                    : [TREE_KEYS.open, TREE_KEYS.close];
                if (
                    onBranchToggle &&
                    event.target === row &&
                    row.hasAttribute('aria-expanded') &&
                    matchesShortcut(event, `${open} ${close}`)
                ) {
                    event.preventDefault();
                    onBranchToggle(key, matchesShortcut(event, open));
                    return;
                }
                if (recordKeydown(event, row, arrows, () => context.options().onRowToggle?.(key)))
                    roving.keydown(event, row);
            },
        };
    },
    slots: (slot) => ({
        root: slot({ keys: { none: 'Each row takes the keys that move along the rows.' } }),
        row: slot<RowProps>({
            role: 'row',
            focus: 'roving',
            props: { value: 'string', index: 'number' },
            attrs: (state, part) => ({ tabindex: part.api.roving.tabIndex(state, part) }),
            on: {
                keydown: (event, { el, api, key }) => {
                    if (el) api.keydown(event as KeyboardEvent, el, key);
                },
                // A row takes the tab stop once anything in it has the focus, such as its checkbox after a click.
                focusin: (_event, { api, key }) => api.roving.remember(key),
            },
            bind: (el, part) => {
                const cleanups = [part.api.roving.bind(el, part), part.api.recovery.bind(el, part)];
                return () => cleanups.forEach((cleanup) => cleanup());
            },
        }),
    }),
    agent: { actions: [] },
});
