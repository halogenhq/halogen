import type { FormStore } from '@halogenhq/core';
import { itemKeys, listEdits, type ListEdits } from '@halogenhq/core/list-fields';
import type { FormDataConvertible } from '@inertiajs/core';
import type { MaybeRefOrGetter } from 'vue';
import type { FormContext, ListComponent } from '@/components/form/form-field';
import { useFormSelector } from '@/lib/use-form-store';
import { useItemFocus } from '@/lib/use-item-focus';
import { useOfferBack } from '@/lib/use-offer-back';
import { useWhileMounted } from '@/lib/use-while-mounted';

export type ListFieldProps<Name extends ListComponent['component']> = {
    component: Extract<ListComponent, { component: Name }>;
    context: FormContext;
    id: string;
    error?: string;
    disabled: boolean;
};

// The list's edits, with the focus that follows an item as it comes or goes, and a deleted item offered back.
export function useListEdits<T extends FormDataConvertible>(
    store: FormStore,
    field: () => ListComponent,
    keys: MaybeRefOrGetter<string[]>,
    root: MaybeRefOrGetter<HTMLElement | null>,
): ListEdits<T> {
    const edits = listEdits<T>(store, field);
    const { focusAdded, focusAfter, follow } = useItemFocus(root, keys);
    useWhileMounted(() => follow(store, () => itemKeys(store.getSnapshot(), field().name)));
    const insert = (index: number, item: T) => {
        const key = edits.insert(index, item);
        focusAdded(key);
        return key;
    };
    const offerBack = useOfferBack<T>(insert);
    return {
        ...edits,
        insert,
        remove: (index, heading) => {
            focusAfter(index);
            offerBack(index, edits.remove(index), heading);
        },
    };
}

// `initial` holds those of the items that the field first drew.
export function useItemKeys(store: FormStore, name: () => string) {
    const keys = useFormSelector(store, (form) => itemKeys(form, name()));
    return { keys, initial: new Set(keys.value) };
}
