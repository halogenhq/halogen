import { changeField, type FormSnapshot, type FormStore } from '@halogenhq/core';
import { inOrder } from '@halogenhq/core/sortable';
import type { FormDataConvertible } from '@inertiajs/core';
import { untrack } from 'svelte';
import type { FormContext, ListComponent } from '@/components/form/form-field';
import { useItemFocus } from '@/lib/use-item-focus.svelte';
import { useOfferBack } from '@/lib/use-offer-back.svelte';

export type ListFieldProps<Name extends ListComponent['component']> = {
    component: Extract<ListComponent, { component: Name }>;
    context: FormContext;
    id: string;
    error?: string;
    disabled: boolean;
};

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
        reorderableWithButtons?: boolean;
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
        buttons: reorder && !!component.reorderableWithButtons,
        clone: !disabled && !!component.cloneable && !full,
    };
}

export type ListEdits<T> = {
    move: (index: number, to: number) => void;
    // Answers the item's key.
    insert: (index: number, item: T) => string;
    // `heading` names the item in the toast that offers it back.
    remove: (index: number, heading: string) => void;
    // `order` is a move's order of the items' keys.
    reorder: (order: string[]) => void;
};

export type ItemKeys = { current: string[]; initial: ReadonlySet<string> };

// A change reads the items as it is made, since the list draws again only as they come, go or move, and writes them with
// their keys, which follow them. The focus follows an item as it comes or goes, and a deleted item is offered back.
// `id` is the component's own, from `$props.id()`.
export function useListEdits<T extends FormDataConvertible>(
    id: string,
    store: FormStore,
    field: () => ListComponent,
    keys: ItemKeys,
    root: () => HTMLElement | undefined,
): ListEdits<T> {
    const items = () => itemsOf(store.getSnapshot(), field().name) as T[];
    const write = (next: T[], nextKeys: string[]) => {
        const before = keys.current;
        store.moveItems(
            field().name,
            nextKeys.map((key) => before.indexOf(key)),
        );
        keys.current = nextKeys;
        changeField(store, field(), next);
    };
    const { focusAdded, focusAfter } = useItemFocus(root, () => keys.current);
    const add = (index: number, item: T) => {
        const key = newKey();
        focusAdded(key);
        write(insert(items(), index, item), insert(keys.current, index, key));
        return key;
    };
    const offerBack = useOfferBack<T>(id, (index, item) => add(Math.min(index, keys.current.length), item));
    return {
        move: (index, to) => write(swap(items(), index, to), swap(keys.current, index, to)),
        insert: add,
        remove: (index, heading) => {
            const item = items()[index];
            focusAfter(index);
            write(remove(items(), index), remove(keys.current, index));
            offerBack(index, item, heading);
        },
        reorder: (order) => write(inOrder(items(), keys.current, order), order),
    };
}

export function itemsOf({ values }: FormSnapshot, name: string): unknown[] {
    const value = values[name];
    return Array.isArray(value) ? value : [];
}

let lastKey = 0;

function newKey() {
    lastKey += 1;
    return `item-${lastKey}`;
}

const newKeys = (count: number) => Array.from({ length: count }, newKey);

// An item's key follows it as items move. A list that changes length without the field, such as a reset one, takes new
// keys.
export function useItemKeys(count: () => number): ItemKeys {
    let held = $state.raw(newKeys(untrack(count)));
    const current = $derived(held.length === count() ? held : newKeys(count()));
    return {
        get current() {
            return current;
        },
        set current(next) {
            held = next;
        },
        initial: new Set(untrack(() => held)),
    };
}

function swap<T>(list: T[], index: number, to: number) {
    const next = [...list];
    [next[index], next[to]] = [next[to], next[index]];
    return next;
}

function insert<T>(list: T[], index: number, value: T) {
    return [...list.slice(0, index), value, ...list.slice(index)];
}

function remove<T>(list: T[], index: number) {
    return list.filter((_, at) => at !== index);
}
