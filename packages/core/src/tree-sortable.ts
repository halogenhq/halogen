/** @module @internal */

// `@halogenhq/core/tree-sortable`: the rows of a table's tree, which the user moves to another place or another parent,
// on UI SDK's `createTreeReorder`. Only the chunk of the rows that move imports it, so the table leaves it out.

import {
    createChange,
    createTreeReorder,
    definePrimitive,
    elements,
    subtreeEnd,
    treeReorderMessage,
    type ChangeDetails,
    type TreePlace,
    type TreeReorderDraft,
    type TreeReorderMessage,
    type TreeReorderReason,
    type TreeReorderRow,
} from '@ui-sdk/core';
import { guardDrag } from './drag-guard';
import type { MessageKey, Translator } from './i18n';
import type { RecordTree } from './tree-rows';

export type { TreeReorderRow } from '@ui-sdk/core';

export type TreeMoveDetails = ChangeDetails<TreeReorderReason> & { key: string } & TreePlace;

type TreeSortableOptions = {
    // The rows in reading order, with a depth from 0, those of a closed branch too.
    value?: TreeReorderRow[];
    // Runs once per move, as the row drops. `details.cancel()` puts it back.
    onValueChange?: (value: TreeReorderRow[], details: TreeMoveDetails) => void;
    // The most levels, counted from 1.
    maxDepth?: number;
    // The pixels of a level.
    indent?: number;
    // What screen readers hear at each step (see `treeSortableMessage`).
    message?: (message: TreeReorderMessage) => string;
};

// `label` is what screen readers call the row at each step.
type HandleProps = { value: string; label?: string };

// Where a press moves a row: past the row beside it, under the one before it, or out of its parent.
export type TreeStep = 'up' | 'down' | 'in' | 'out';

type MoveProps = { id?: string; item: string; to: TreeStep };

type TreeSortableState = { value: TreeReorderRow[]; moving: TreeReorderDraft | null };

export const treeSortable = definePrimitive({
    name: 'tree-sortable',
    options: { value: 'value', onValueChange: 'callback', maxDepth: 'number', indent: 'number', message: 'value' },
    controlled: ['value'],
    state: (options: TreeSortableOptions): TreeSortableState => ({ value: options.value ?? [], moving: null }),
    sync: (options) => (options.value === undefined ? {} : { value: options.value }),
    api: (context) => {
        const change = createChange(context);
        const handle = (key: string) =>
            elements<HandleProps>(context, 'handle').find(({ props }) => props.value === key)?.props;
        // From 0, as UI SDK counts them.
        const maxDepth = () => (context.options().maxDepth ?? Infinity) - 1;
        return {
            maxDepth,
            reorder: createTreeReorder<TreeSortableState>(context, {
                key: 'value',
                draft: 'moving',
                set: (value, details) => change('value', value, details),
                indent: () => context.options().indent ?? 24,
                maxDepth,
                label: (key) => handle(key)?.label,
                message: (message) => context.options().message?.(message) ?? treeReorderMessage(message),
                preview: true,
            }),
        };
    },
    slots: (slot) => ({
        root: slot<{}, { rows: TreeReorderRow[]; moving: string[] }>({
            keys: { none: 'Each handle takes the keys that move its row.' },
            state: (state, { api }) => ({ rows: api.reorder.rows(state), moving: state.moving?.keys ?? [] }),
        }),
        item: slot<{ value: string }>({
            props: { value: 'string' },
            keys: { none: "The row's handle takes the keys that move it." },
            attrs: (state, { api, key }) => ({
                'data-dragging': api.reorder.dragging(state, key) ? '' : undefined,
                'data-moving': api.reorder.moving(state, key) ? '' : undefined,
            }),
            bind: (el, { api, key }) => api.reorder.bind(el, key),
        }),
        handle: slot<HandleProps>({
            role: 'button',
            focus: 'native',
            press: { none: "createTreeReorder's keydown picks the row up and drops it on Space and Enter." },
            props: { value: 'string', label: 'string' },
            attrs: (state, { api, key }) => ({
                type: 'button',
                'aria-pressed': String(api.reorder.moving(state, key)),
            }),
            on: {
                keydown: (event, { api, key }) => {
                    if (api.reorder.keydown(event as KeyboardEvent, key)) event.stopPropagation();
                },
                pointerdown: (event, { api, key, store }) => {
                    guardDrag(
                        event as PointerEvent,
                        store,
                        ({ moving }) => !!moving?.pointer && moving.keys.length > 0,
                    );
                    api.reorder.pointerdown(event as PointerEvent, key);
                },
            },
        }),
        // Moves its row by a press alone, on a button or a menu's item. `around` is the row that it goes under or
        // leaves.
        move: slot<MoveProps, { disabled: boolean; around?: string }>({
            focus: { none: "The menu's item that draws it takes the focus." },
            props: { id: 'id', item: 'string', to: 'string' },
            state: (state, { api, props: { item, to } }) => {
                const place = treePlaceOf(api.reorder.rows(state), item, to, api.maxDepth());
                return { disabled: !place, around: place?.around };
            },
            press: ({ api, props: { item, to }, store }) => {
                const place = treePlaceOf(api.reorder.rows(store.get()), item, to, api.maxDepth());
                if (place) api.reorder.move(item, place.before, place.depth);
            },
        }),
    }),
    agent: { actions: [] },
});

// The nearest row above that is no deeper than `depth`.
function rowAbove(rows: readonly TreeReorderRow[], index: number, depth: number) {
    let at = index - 1;
    while (at >= 0 && rows[at].depth > depth) at -= 1;
    return at;
}

type Place = { before: string | null; depth: number; around?: string };

// Nothing where the row can't go. `before` is the row that it then stands before, or null at the end.
export function treePlaceOf(
    rows: readonly TreeReorderRow[],
    key: string,
    to: TreeStep,
    maxDepth = Infinity,
): Place | undefined {
    const at = rows.findIndex((row) => row.key === key);
    if (at < 0) return;
    const { depth } = rows[at];
    const end = subtreeEnd(rows, at);
    const keyAt = (index: number) => rows[index]?.key ?? null;
    const sibling = rows[rowAbove(rows, at, depth)];
    const previous = sibling?.depth === depth ? sibling.key : undefined;
    if (to === 'up') return previous === undefined ? undefined : { before: previous, depth };
    if (to === 'down') return rows[end]?.depth === depth ? { before: keyAt(subtreeEnd(rows, end)), depth } : undefined;
    if (to === 'in') {
        const deepest = Math.max(...rows.slice(at, end).map((row) => row.depth));
        if (previous === undefined || deepest >= maxDepth) return;
        return { before: keyAt(end), depth: depth + 1, around: previous };
    }
    const parent = rowAbove(rows, at, depth - 1);
    if (parent < 0) return;
    return { before: keyAt(subtreeEnd(rows, parent)), depth: depth - 1, around: rows[parent].key };
}

const MESSAGES: Record<TreeReorderMessage['type'], MessageKey> = {
    grab: 'table.tree.grab',
    move: 'table.tree.move',
    drop: 'table.tree.drop',
    cancel: 'table.tree.cancel',
};

export function treeSortableMessage(t: Translator): (message: TreeReorderMessage) => string {
    return ({ type, label, parent, position, total }) =>
        t(MESSAGES[type], {
            label,
            place:
                parent === undefined
                    ? t('table.tree.at_top', { position, total })
                    : t('table.tree.under', { parent, position, total }),
        });
}

export function treeRowsOf({ nodes }: RecordTree): TreeReorderRow[] {
    return nodes.keys().map((key) => ({ key, depth: nodes.level(key) - 1 }));
}

// The rows to draw of those that a move shows: none of a closed branch, but the ones that move.
export function drawnRows(
    rows: readonly TreeReorderRow[],
    closed: ReadonlySet<string>,
    moving: readonly string[],
): TreeReorderRow[] {
    const moves = new Set(moving);
    let shut = Infinity;
    return rows.filter(({ key, depth }) => {
        const isDrawn = depth <= shut || moves.has(key);
        if (depth <= shut) shut = closed.has(key) ? depth : Infinity;
        return isDrawn;
    });
}
