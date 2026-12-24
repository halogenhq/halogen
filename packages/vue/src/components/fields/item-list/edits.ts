import { changeField, type FormSnapshot, type FormStore } from '@halogenhq/core';
import { inOrder } from '@halogenhq/core/sortable';
import type { FormDataConvertible } from '@inertiajs/core';
import { shallowRef, watch, type MaybeRefOrGetter, type ShallowRef } from 'vue';
import type { FormContext, ListComponent } from '@/components/form/form-field';
import { useItemFocus } from '@/lib/use-item-focus';
import { useOfferBack } from '@/lib/use-offer-back';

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

// A change reads the items as it is made, since the list draws again only as they come, go or move, and writes them with
// their keys, which follow them. The focus follows an item as it comes or goes, and a deleted item is offered back.
export function useListEdits<T extends FormDataConvertible>(
    store: FormStore,
    field: () => ListComponent,
    keys: ShallowRef<string[]>,
    root: MaybeRefOrGetter<HTMLElement | null>,
): ListEdits<T> {
    const items = () => itemsOf(store.getSnapshot(), field().name) as T[];
    const write = (next: T[], nextKeys: string[]) => {
        store.moveItems(
            field().name,
            nextKeys.map((key) => keys.value.indexOf(key)),
        );
        keys.value = nextKeys;
        changeField(store, field(), next);
    };
    const { focusAdded, focusAfter } = useItemFocus(root, keys);
    const add = (index: number, item: T) => {
        const key = newKey();
        focusAdded(key);
        write(insert(items(), index, item), insert(keys.value, index, key));
        return key;
    };
    const offerBack = useOfferBack<T>((index, item) => add(Math.min(index, keys.value.length), item));
    return {
        move: (index, to) => write(swap(items(), index, to), swap(keys.value, index, to)),
        insert: add,
        remove: (index, heading) => {
            const item = items()[index];
            focusAfter(index);
            write(remove(items(), index), remove(keys.value, index));
            offerBack(index, item, heading);
        },
        reorder: (order) => write(inOrder(items(), keys.value, order), order),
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
export function useItemKeys(count: () => number) {
    const keys = shallowRef(newKeys(count()));
    const initial = new Set(keys.value);
    watch(count, (next) => {
        if (keys.value.length !== next) keys.value = newKeys(next);
    });
    return { keys, initial };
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
