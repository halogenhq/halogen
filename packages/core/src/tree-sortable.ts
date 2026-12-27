// `@halogenhq/core/tree-sortable`: the rows of a table's tree, which the user moves to another place or another parent,
// on UI SDK's `createTreeReorder`. Only the chunk of the rows that move imports it, so the table leaves it out.

import {
    createChange,
    createTreeReorder,
    definePrimitive,
    elements,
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

export type TreeSortableOptions = {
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

// `label` is what screen readers call the row at each step. A `fixed` row stays where it is.
type HandleProps = { value: string; label?: string; fixed?: boolean };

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
        return {
            reorder: createTreeReorder<TreeSortableState>(context, {
                key: 'value',
                draft: 'moving',
                set: (value, details) => change('value', value, details),
                indent: () => context.options().indent ?? 24,
                maxDepth: () => (context.options().maxDepth ?? Infinity) - 1,
                disabled: (key) => handle(key)?.fixed === true,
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
            props: { value: 'string', label: 'string', fixed: 'boolean' },
            attrs: (state, { api, key, props }) => ({
                type: 'button',
                'aria-pressed': String(api.reorder.moving(state, key)),
                'aria-disabled': props.fixed ? 'true' : undefined,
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
    }),
    agent: { actions: [] },
});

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
