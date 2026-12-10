/**
 * The entry `@halogenhq/core/sortable`: the behavior of a list whose items the user reorders, as every list field does
 * (a repeater's items, a builder's blocks, a file field's files and a tags input's tags), on UI SDK's `createReorder`.
 * A renderer draws its parts: the list, each item, and each item's handle, a button that a pointer drags and that
 * Space or Enter picks up for the arrow keys, Home and End to move and Space or Enter to drop, while Escape puts it
 * back. Screen readers hear the pickup, each step and the drop, in the panel's language. Only the list fields' chunks
 * import it, so the shell leaves it out.
 */

import {
    createChange,
    createReorder,
    definePrimitive,
    reorderMessage,
    type ReorderDraft,
    type ReorderMessage,
    type ReorderOrientation,
} from '@ui-sdk/core';
import type { MessageKey, Translator } from './i18n';

/** The options of a sortable list: its items' keys in order, the callback that takes a new order, and its words. */
export type SortableOptions = {
    /** The keys of the items, in order. */
    value?: string[];
    /** Takes the order that a drop leaves, once per move. */
    onValueChange?: (value: string[]) => void;
    /** Whether the items run top to bottom, which is the default, along a line, or wrap in rows. */
    orientation?: ReorderOrientation;
    /** What screen readers call the item of `key`, such as its heading. */
    label?: (key: string) => string | undefined;
    /** What screen readers hear at each step, in the panel's language (see `sortableMessage`). */
    message?: (message: ReorderMessage) => string;
};

type SortableState = { value: string[]; moving: ReorderDraft | null };

/**
 * A list that the user reorders by dragging an item's handle, or from the keyboard on the handle. Its `root` shares
 * the order to draw, which is the order the move shows while an item is up. Each `item` joins the list, and holds
 * `data-dragging` while a pointer drags it and `data-moving` while it is up. Its `handle` takes the press and the
 * keys, and stops the keys it handles from reaching the controls around it, such as a combobox's chips; a renderer
 * gives it `touch-action: none` as a class, so that a finger drags the item rather than scrolls the page. No action is
 * an agent's until the agent bridge, which comes after v1 (D53).
 */
export const sortable = definePrimitive({
    name: 'sortable',
    options: { value: 'list', onValueChange: 'callback', orientation: 'string', label: 'value', message: 'value' },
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
                set: (value, details) => change('value', value, details),
                orientation: () => context.options().orientation ?? 'vertical',
                label: (key) => context.options().label?.(key),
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
        handle: slot<{ value: string }>({
            role: 'button',
            focus: 'native',
            press: { none: "createReorder's keydown picks the item up and drops it on Space and Enter." },
            props: { value: 'string' },
            attrs: (state, { api, key }) => ({
                type: 'button',
                'aria-pressed': String(api.reorder.moving(state, key)),
            }),
            on: {
                keydown: (event, { api, key }) => {
                    if (api.reorder.keydown(event as KeyboardEvent, key)) event.stopPropagation();
                },
                pointerdown: (event, { api, key }) => api.reorder.pointerdown(event as PointerEvent, key),
            },
        }),
    }),
    agent: { actions: [] },
});

const MESSAGES: Record<ReorderMessage['type'], MessageKey> = {
    grab: 'forms.fields.sortable.grab',
    move: 'forms.fields.sortable.move',
    drop: 'forms.fields.sortable.drop',
    cancel: 'forms.fields.sortable.cancel',
};

/** What screen readers hear at each step of a move, from the panel's catalog through `t`. */
export function sortableMessage(t: Translator): (message: ReorderMessage) => string {
    return ({ type, label, position, total }) => t(MESSAGES[type], { label, position, total });
}

/** The items of `list` in `order`, by the key of each in `keys`: the order that a move shows, or a drop leaves. */
export function inOrder<T>(list: readonly T[], keys: readonly string[], order: readonly string[]): T[] {
    return order.flatMap((key) => {
        const index = keys.indexOf(key);
        return index < 0 ? [] : [list[index]];
    });
}
