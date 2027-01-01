/** @module @internal */

// `@halogenhq/core/list-fields`: what a repeater's and a builder's items may do and are named, their edits and the focus
// that follows them.

import type { FormDataConvertible } from '@inertiajs/core';
import { shownFields, type FormField } from './components';
import type { Alignment, BuilderBlock, Repeater, RepeaterColumn } from './contract.gen';
import { valueText } from './field-text';
import { changeField, flushField, type FormSnapshot, type FormStore } from './form-store';
import type { FormValues } from './form-values';
import type { Locale, Translator } from './i18n';
import { isObject } from './json';
import { isBlankText } from './whitespace';

// By the list's options, its lock and whether it is full.
export type ListAbilities = {
    add: boolean;
    delete: boolean;
    reorder: boolean;
    buttons: boolean;
    clone: boolean;
};

export function listAbilities(
    component: {
        withoutAdding?: boolean;
        withoutDeleting?: boolean;
        withoutReordering?: boolean;
        withoutReorderingButtons?: boolean;
        cloneable?: boolean;
    },
    disabled: boolean,
    full: boolean,
): ListAbilities {
    const reorder = !disabled && !component.withoutReordering;
    return {
        add: !disabled && !component.withoutAdding && !full,
        delete: !disabled && !component.withoutDeleting,
        reorder,
        buttons: reorder && !component.withoutReorderingButtons,
        clone: !disabled && !!component.cloneable && !full,
    };
}

// What the user asked of every item at once. Each press is an object of its own, so an item that they fold by hand
// follows the next press too.
export type Fold = { open: boolean };

// Whether the list offers to fold its items all at once: two or more that each fold, as no row of a table does.
export function foldsTogether(
    { collapsible, table, simple }: { collapsible?: boolean; table?: unknown[]; simple?: boolean },
    count: number,
): boolean {
    return !!collapsible && !table?.length && !simple && count > 1;
}

export function itemLabel(item: FormValues, repeater: Repeater, locale: Locale) {
    const value = repeater.itemLabel ? item[repeater.itemLabel] : undefined;
    if ((typeof value !== 'string' || isBlankText(value)) && typeof value !== 'number') return;
    const field = shownFields(repeater.children).find(({ name }) => name === repeater.itemLabel);
    return valueText(field, value, locale) ?? String(value);
}

// An item without its label yet is "Item 3", which already holds its number, so only a label takes one.
export function itemHeading({ itemNumbers }: Repeater, index: number, label: string | undefined, t: Translator) {
    if (label === undefined) return t('forms.fields.repeater.item', { position: index + 1 });
    return itemNumbers ? t('forms.fields.repeater.numbered', { position: index + 1, label }) : label;
}

type BlockGroup = { heading?: string; blocks: BuilderBlock[] };

// In the order that the groups first come, the types of no group first.
export function blockGroups(blocks: BuilderBlock[]): BlockGroup[] {
    const groups: BlockGroup[] = [{ blocks: [] }];
    for (const block of blocks) {
        const heading = block.group ?? undefined;
        let group = groups.find((candidate) => candidate.heading === heading);
        if (!group) {
            group = { heading, blocks: [] };
            groups.push(group);
        }
        group.blocks.push(block);
    }
    return groups.filter((group) => group.blocks.length > 0);
}

// A column's width is its minimum too, so that a narrow form scrolls the table sideways rather than squeeze a column's
// control. A column without one gives its room to the buttons of the row: the menu of moves and each extra action.
export function columnSize({ width }: RepeaterColumn, { extraItemActions = [] }: Repeater, { buttons }: ListAbilities) {
    if (width) return { width, minWidth: width };
    const taken = 8 * (Number(buttons) + extraItemActions.length);
    return { minWidth: `calc(var(--spacing) * ${Math.max(24, 48 - taken)})` };
}

// A text is aligned within its input, and a toggle or a checkbox within the cell. Stacked, each follows its label.
export const CELL_ALIGNMENTS: Record<Alignment, string> = {
    start: '',
    center: '@xl/rows:text-center @xl/rows:[&_input]:text-center @xl/rows:[&_[data-orientation=horizontal]]:justify-center @xl/rows:[&_[data-slot=field-content]]:flex-none',
    end: '@xl/rows:text-end @xl/rows:[&_input]:text-end @xl/rows:[&_[data-orientation=horizontal]]:justify-end @xl/rows:[&_[data-slot=field-content]]:flex-none',
};

export type ListEdits<T> = {
    // Answers the item's key.
    insert: (index: number, item: T) => string;
    // `heading` names the item in the toast that offers it back.
    remove: (index: number, heading: string) => void;
    // `order` is a move's order of the items' keys.
    reorder: (order: string[]) => void;
};

export function itemsOf({ values }: Pick<FormSnapshot, 'values'>, name: string): unknown[] {
    const value = values[name];
    return Array.isArray(value) ? value : [];
}

// A builder's item names the type of its block.
export function blockType(item: unknown): string {
    return isObject(item) ? String(item.type ?? '') : '';
}

// What an item is drawn under, which follows it as the list's items come, go and move. A list that changed length
// otherwise, such as a reset one, goes by its items' places again.
export function itemKeys({ values, itemKeys }: Pick<FormSnapshot, 'values' | 'itemKeys'>, name: string): string[] {
    const items = itemsOf({ values }, name);
    const kept = itemKeys[name];
    return kept?.length === items.length ? kept : items.map((_, place) => `item-at-${place}`);
}

// A change reads the items as it is made, since the list draws again only as they come, go or move.
export function listEdits<T extends FormDataConvertible>(
    store: FormStore,
    field: () => FormField,
): Omit<ListEdits<T>, 'remove'> & { remove: (index: number) => T } {
    const items = () => itemsOf(store.getSnapshot(), field().name) as T[];
    const keys = () => itemKeys(store.getSnapshot(), field().name);
    const places = () => items().map((_, place) => place);
    const write = (from: number[], next: T[]) => {
        store.moveItems(field().name, from, () => changeField(store, field(), next));
        flushField(store, field());
    };
    return {
        insert: (index, item) => {
            const at = Math.min(index, items().length);
            write(insertAt(places(), at, -1), insertAt(items(), at, item));
            return keys()[at];
        },
        remove: (index) => {
            const item = items()[index];
            write(removeAt(places(), index), removeAt(items(), index));
            return item;
        },
        reorder: (order) => {
            const before = keys();
            const from = order.map((key) => before.indexOf(key)).filter((place) => place >= 0);
            write(
                from,
                from.map((place) => items()[place]),
            );
        },
    };
}

function insertAt<T>(list: T[], index: number, value: T): T[] {
    return [...list.slice(0, index), value, ...list.slice(index)];
}

function removeAt<T>(list: T[], index: number): T[] {
    return list.filter((_, at) => at !== index);
}

const FIELDS = 'input, select, textarea, [role=combobox], [role=radio], [role=switch], [contenteditable=true]';

// The focus of a list whose items come and go: an added item's first field, and after a delete the next item, then the
// one before, then the list's Add. Each item is marked `data-item`, and Add `data-item-add`.
export function itemFocus() {
    let pending: { key?: string; fields: boolean } | undefined;
    // A nested list has items of its own.
    const itemsIn = (list: HTMLElement) =>
        [...list.querySelectorAll('[data-item]')].filter(
            (item) => !list.contains(item.parentElement!.closest('[data-item]')),
        );
    return {
        added: (key: string) => void (pending = { key, fields: true }),
        removed: (keys: string[], index: number) =>
            void (pending = { key: keys[index + 1] ?? keys[index - 1], fields: false }),
        // The same for an item that goes without the user's Delete, as one that a hook removes, if it holds the focus.
        follow: (root: () => HTMLElement | null | undefined, store: FormStore, keysOf: () => string[]) => {
            let keys = keysOf();
            return store.subscribe(() => {
                const before = keys;
                keys = keysOf();
                const list = root();
                const held = list ? itemsIn(list).findIndex((item) => item.contains(document.activeElement)) : -1;
                if (held < 0 || held >= before.length || keys.includes(before[held])) return;
                const nearest = [...before.slice(held), ...before.slice(0, held).reverse()];
                pending = { key: nearest.find((key) => keys.includes(key)), fields: false };
            });
        },
        // Once the page shows the items of `keys`.
        settle: (list: HTMLElement | null | undefined, keys: string[]) => {
            const next = pending;
            if (!list || !next) return;
            pending = undefined;
            const item = next.key === undefined ? undefined : itemsIn(list)[keys.indexOf(next.key)];
            const places = [
                ...(item && next.fields ? item.querySelectorAll<HTMLElement>(FIELDS) : []),
                ...(item ? item.querySelectorAll<HTMLElement>(`button, ${FIELDS}`) : []),
                ...list.querySelectorAll<HTMLElement>(':scope > [data-item-add]'),
                list,
            ];
            // After the page has drawn, since a tooltip that the focus opens renders its text at once.
            queueMicrotask(() => {
                for (const place of places) {
                    if (place !== list && place.tabIndex < 0) continue;
                    place.focus();
                    if (document.activeElement === place) return;
                }
            });
        },
    };
}
