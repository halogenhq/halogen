/**
 * The entry `@halogenhq/core/rows`: how the keyboard moves along a table's rows, on UI SDK's `createRovingFocus` and
 * `createFocusRecovery`. The rows are one tab stop, the row that last held the focus, keyed by its record's key. ↑ and
 * ↓ move along them, Home and End to the first and the last; on the row itself, Enter follows its link and Space
 * selects it, and `x` selects it from anywhere in the row. The keys leave a field, which types them, and an open popup,
 * which moves along its own items, alone. A row that leaves with the focus, as a deleted record's, hands it to the row
 * that takes its place, or the last. A renderer draws its parts: the rows' body and each row. Only the table's chunk
 * imports it, so the shell leaves it out.
 */

import { createFocusRecovery, createRovingFocus, definePrimitive } from '@ui-sdk/core';
import { matchesShortcut } from '@ui-sdk/core/shortcuts';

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

/** The options of a table's rows. */
export type RowsOptions = {
    /** Selects the row of the record `key`, or deselects it, when it can be selected. */
    onRowToggle?: (key: string) => void;
};

type RowsState = { focused: string | null };

type RowProps = {
    /** The key of the row's record. */
    value: string;
    /** Where the row is among those the table shows, which a row that leaves hands the focus by. */
    index: number;
};

/**
 * A table's rows. The focus stays out of a field and an open popup in a row: UI SDK renders a row's popups, such as
 * its action menu, in place, so their keys bubble up through the row.
 */
export const rows = definePrimitive({
    name: 'rows',
    options: { onRowToggle: 'callback' },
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
                const target = event.target as Element;
                if (event.defaultPrevented || target.closest('input, textarea, select, [contenteditable], [popover]')) {
                    return;
                }
                const onRow = target === row;
                const select = matchesShortcut(event, 'x') || (onRow && matchesShortcut(event, 'space'));
                if (select || (onRow && matchesShortcut(event, ROW_KEYS.open))) {
                    event.preventDefault();
                    if (select) context.options().onRowToggle?.(key);
                    else row.querySelector<HTMLElement>('a[href]')?.click();
                    return;
                }
                // Home and End move along the rows only from the row itself, since a control in it may take them.
                if (onRow || matchesShortcut(event, `${ROW_KEYS.previous} ${ROW_KEYS.next}`))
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
