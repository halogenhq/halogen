import { changeField, type FormStore } from '@halogenhq/core';
import { removeAt, type ListEdits, insertAt, newItemKey, itemsOf } from '@halogenhq/core/list-fields';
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
        const key = newItemKey();
        focusAdded(key);
        write(insertAt(items(), index, item), insertAt(keys.value, index, key));
        return key;
    };
    const offerBack = useOfferBack<T>((index, item) => add(Math.min(index, keys.value.length), item));
    return {
        insert: add,
        remove: (index, heading) => {
            const item = items()[index];
            focusAfter(index);
            write(removeAt(items(), index), removeAt(keys.value, index));
            offerBack(index, item, heading);
        },
        reorder: (order) => write(inOrder(items(), keys.value, order), order),
    };
}

const newKeys = (count: number) => Array.from({ length: count }, newItemKey);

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
