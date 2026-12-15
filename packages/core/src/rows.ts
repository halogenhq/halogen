// `@halogenhq/core/rows`: how the keyboard moves along a table's rows, on UI SDK's `createRovingFocus` and
// `createFocusRecovery`. Only the table's chunk imports it, so the shell leaves it out.

import { createFocusRecovery, createRovingFocus, definePrimitive } from '@ui-sdk/core';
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

export type RowsOptions = {
    // Selects or deselects the row, when it can be selected.
    onRowToggle?: (key: string) => void;
};

type RowsState = { focused: string | null };

type RowProps = {
    // The key of the row's record.
    value: string;
    // A row that leaves with the focus hands it to the row that takes its index, or to the last.
    index: number;
};

// The rows are one tab stop, the row that last held the focus. The keys leave a field and an open popup alone: UI SDK
// renders a cell's popups, such as a select's list, in place, so their keys bubble up through the row.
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
