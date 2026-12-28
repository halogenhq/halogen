/** @module @internal */

// `@halogenhq/core/icon-grid`: the grid that an icon picker chooses from, whose rows render as they scroll into view.
// Only the picker's chunk imports it, so the shell leaves it out.

import {
    byCell,
    createGridFocus,
    createVirtualizer,
    css,
    definePrimitive,
    dispatch,
    selects,
    type ChangeDetails,
    type GridCell,
    type VirtualItem,
} from '@ui-sdk/core';

type IconGridOptions = {
    // How many icons the grid holds, which grows as more load.
    count: number;
    columns: number;
    // A cell's side, in pixels.
    cellSize: number;
    onSelect?: (value: string, details: ChangeDetails<'item-press'>) => void;
    // The last rows show, so that more icons may load. It runs once for each count.
    onEnd?: () => void;
};

type IconGridState = { count: number; columns: number; active: GridCell | null; rows: VirtualItem[]; size: number };

type CellProps = GridCell & { id: string; value: string; selected?: boolean };

const VISIBLE_ROWS = 6;

const rowsOf = ({ count, columns }: IconGridState) => Math.ceil(count / columns);

export const iconGrid = definePrimitive({
    name: 'icon-grid',
    options: { count: 'number', columns: 'number', cellSize: 'number', onSelect: 'callback', onEnd: 'callback' },
    state: ({ count, columns }: IconGridOptions): IconGridState => ({
        count,
        columns,
        active: null,
        rows: [],
        size: 0,
    }),
    sync: ({ count, columns }) => ({ count, columns }),
    api: (context) => {
        const { options, store, onDestroy } = context;
        const rowCount = () => rowsOf(store.get());
        const virtual = createVirtualizer({
            count: rowCount,
            estimate: () => options().cellSize,
            endThreshold: VISIBLE_ROWS,
            // The focus stays on its cell while the user scrolls elsewhere.
            keep: () => {
                const active = store.get().active;
                return active ? [active.row] : [];
            },
            onEnd: () => options().onEnd?.(),
        });
        const read = () => store.set({ rows: virtual.items(), size: virtual.size() });
        onDestroy(virtual.subscribe(read));
        let count = options().count;
        onDestroy(
            store.subscribe(() => {
                if (count === store.get().count) return;
                count = store.get().count;
                virtual.refresh();
            }),
        );
        return {
            virtual,
            read,
            focus: createGridFocus<IconGridState>(context, {
                key: 'active',
                rows: rowCount,
                cols: () => store.get().columns,
                pageSize: () => VISIBLE_ROWS,
                disabled: ({ row, col }) => row * store.get().columns + col >= store.get().count,
                reveal: ({ row }) => virtual.scrollToIndex(row),
            }),
            select: (value: string, event?: Event) =>
                dispatch(context, 'onSelect', value, { reason: 'item-press', event }),
        };
    },
    slots: (slot) => ({
        root: slot({
            role: 'grid',
            keys: { none: 'Focus stays on a cell, which takes the keys.' },
            state: ({ rows, size }) => ({ rows, size }),
            attrs: (state) => ({
                'aria-rowcount': String(rowsOf(state)),
                'aria-colcount': String(state.columns),
            }),
            bind: (el, { api }) => {
                const disconnect = api.virtual.connect(el);
                api.read();
                return disconnect;
            },
        }),
        row: slot<{ id: string; index: number; start: number }>({
            role: 'row',
            props: { id: 'string', index: 'number', start: 'number' },
            attrs: (_state, { props }) => ({
                'aria-rowindex': String(props.index + 1),
                style: css({ position: 'absolute', transform: `translateY(${props.start}px)` }),
            }),
        }),
        cell: slot<CellProps>({
            role: 'gridcell',
            focus: 'roving',
            props: { id: 'string', value: 'string', row: 'number', col: 'number', selected: 'boolean' },
            selects: selects({ active: byCell }),
            attrs: (state, { props, api }) => ({
                tabindex: api.focus.tabIndex(state, props),
                'aria-colindex': String(props.col + 1),
                'aria-selected': props.selected ? 'true' : 'false',
            }),
            press: ({ api, props }, event) => api.select(props.value, event),
            on: {
                keydown: (event, { api, props }) => {
                    const { key } = event as KeyboardEvent;
                    if (api.focus.keydown(event as KeyboardEvent) || (key !== 'Enter' && key !== ' ')) return;
                    event.preventDefault();
                    api.select(props.value, event);
                },
            },
            bind: (el, { api, props }) => api.focus.bind(el, props),
        }),
    }),
    agent: { actions: [] },
});
