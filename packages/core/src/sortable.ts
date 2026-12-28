/** @module @internal */

// `@halogenhq/core/sortable`: a list whose items the user reorders, on UI SDK's `createReorder`. Only the list fields'
// chunks import it, so the shell leaves it out.

import {
    createChange,
    createReorder,
    definePrimitive,
    elements,
    reorderMessage,
    type ReorderDraft,
    type ReorderMessage,
    type ReorderOrientation,
} from '@ui-sdk/core';
import { guardDrag } from './drag-guard';
import type { MessageKey, Translator } from './i18n';

export type SortableOptions = {
    // The keys of the items, in order.
    value?: string[];
    // Runs once per move, as the item drops. `moved` is its key.
    onValueChange?: (value: string[], details: { moved: string }) => void;
    // `vertical` by default.
    orientation?: ReorderOrientation;
    // Whether a copy of the item follows the pointer, and the page scrolls near its edges, while the item itself moves
    // among the others.
    preview?: boolean;
    // Runs each change to what the list shows, so that a renderer can measure the items around it. It calls `commit` once,
    // before it returns.
    step?: (commit: () => void) => void;
    // What screen readers hear at each step (see `sortableMessage`).
    message?: (message: ReorderMessage) => string;
};

// `label` is what screen readers call the item at each step, or its text by default.
type HandleProps = { value: string; label?: string };

// `by` is how many places a press moves the item, back below zero.
type MoveProps = { id?: string; item: string; by: number };

type SortableState = { value: string[]; moving: ReorderDraft | null };

// The handle stops the keys it handles from reaching the controls around it, such as a combobox's chips. A renderer
// gives it `touch-action: none` as a class, so that a finger drags the item rather than scrolls the page. No action is
// an agent's until the agent bridge, which comes after v1.
export const sortable = definePrimitive({
    name: 'sortable',
    options: {
        value: 'list',
        onValueChange: 'callback',
        orientation: 'string',
        preview: 'boolean',
        step: 'value',
        message: 'value',
    },
    controlled: ['value'],
    state: (options: SortableOptions): SortableState => ({ value: options.value ?? [], moving: null }),
    sync: (options) => (options.value === undefined ? {} : { value: options.value }),
    api: (context) => {
        const change = createChange(context);
        return {
            reorder: createReorder<SortableState>(context, {
                slot: 'item',
                key: 'value',
                draft: 'moving',
                set: (value, details) => change('value', value, { ...details, moved: context.store.get().moving?.key }),
                orientation: () => context.options().orientation ?? 'vertical',
                // Read as a drag starts.
                get preview() {
                    return context.options().preview === true;
                },
                get step() {
                    return context.options().step;
                },
                label: (key) =>
                    elements<HandleProps>(context, 'handle').find(({ props }) => props.value === key)?.props.label,
                message: (message) => context.options().message?.(message) ?? reorderMessage(message),
            }),
        };
    },
    slots: (slot) => ({
        root: slot<{}, { order: string[] }>({
            keys: { none: 'Each handle takes the keys that move its item.' },
            state: (state, { api }) => ({ order: api.reorder.order(state) }),
        }),
        item: slot<{ value: string }>({
            props: { value: 'string' },
            keys: { none: "The item's handle takes the keys that move it." },
            attrs: (state, { api, key }) => ({
                'data-dragging': api.reorder.dragging(state, key) ? '' : undefined,
                'data-moving': api.reorder.moving(state, key) ? '' : undefined,
            }),
            bind: (el, part) => part.api.reorder.bind(el, part),
        }),
        handle: slot<HandleProps>({
            role: 'button',
            focus: 'native',
            press: { none: "createReorder's keydown picks the item up and drops it on Space and Enter." },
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
        // Moves its item by a press alone, on a button or a menu's item.
        move: slot<MoveProps, { disabled: boolean }>({
            focus: { none: "The button or the menu's item that draws it takes the focus." },
            props: { id: 'id', item: 'string', by: 'number' },
            state: (state, { api, props: { item, by } }) => ({
                disabled: !hasPlace(api.reorder.order(state), item, by),
            }),
            press: ({ api: { reorder }, props: { item, by }, store }) => {
                const order = reorder.order(store.get());
                if (!hasPlace(order, item, by) || !reorder.grab(item)) return;
                // As the keyboard does, so the list shows the move before its owner answers.
                reorder.moveTo(order.indexOf(item) + by);
                reorder.drop();
            },
        }),
    }),
    agent: { actions: [] },
});

// Whether the order has a place that far from the item's.
function hasPlace(order: string[], key: string, by: number) {
    const index = order.indexOf(key);
    return index >= 0 && order[index + by] !== undefined;
}

const MESSAGES: Record<ReorderMessage['type'], MessageKey> = {
    grab: 'forms.fields.sortable.grab',
    move: 'forms.fields.sortable.move',
    drop: 'forms.fields.sortable.drop',
    cancel: 'forms.fields.sortable.cancel',
};

export function sortableMessage(t: Translator): (message: ReorderMessage) => string {
    return ({ type, label, position, total }) => t(MESSAGES[type], { label, position, total });
}

// `keys` holds each item's key, and `order` is what a move shows or a drop leaves.
export function inOrder<T>(list: readonly T[], keys: readonly string[], order: readonly string[]): T[] {
    return order.flatMap((key) => {
        const index = keys.indexOf(key);
        return index < 0 ? [] : [list[index]];
    });
}
