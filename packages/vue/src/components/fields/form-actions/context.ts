import type { FormAction, FormStore } from '@halogenhq/core';
import { computed, inject, toValue, type ComputedRef, type InjectionKey, type MaybeRefOrGetter } from 'vue';
import { useFormSelector } from '@/lib/use-form-store';

type Actions = FormAction[] | null | undefined;

// A repeater's and a builder's items show no action, so their fields read the form's own store.
export const FORM_STORE: InjectionKey<FormStore> = Symbol('halogen-form-store');

// Whether `holds` of the form around the field, if it has one.
function useFormHolds(holds: (store: FormStore) => boolean): ComputedRef<boolean> {
    const store = inject(FORM_STORE, null);
    return store ? useFormSelector(store, (_, shown) => holds(shown)) : computed(() => false);
}

export function useIsViewPage(): ComputedRef<boolean> {
    return useFormHolds((store) => store.getSnapshot().operation === 'view');
}

// The input then has a box.
export function useHasAffixActions(...actions: MaybeRefOrGetter<Actions>[]): ComputedRef<boolean> {
    return useFormHolds((store) => actions.some((list) => toValue(list)?.some((action) => store.actionState(action))));
}

// Those that the form shows, each with its state.
export function useShownActions(store: FormStore, actions: MaybeRefOrGetter<Actions>) {
    const states = useFormSelector(store, (_, shown) =>
        (toValue(actions) ?? []).map((action) => shown.actionState(action)),
    );
    return computed(() =>
        (toValue(actions) ?? []).flatMap((action, index) => {
            const state = states.value[index];
            return state ? [{ action, state }] : [];
        }),
    );
}

// Those of the form around the field. A field outside a form, such as a filter's, has none.
export function useFormActions(actions: () => Actions) {
    const store = inject(FORM_STORE, null);
    return { store, shown: store ? useShownActions(store, actions) : computed(() => []) };
}
