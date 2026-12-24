import type { FormAction, FormStore, RecordActionState } from '@halogenhq/core';
import { getContext } from 'svelte';
import { useFormSelector } from '@/lib/use-form-store.svelte';
import type { Current } from '@/lib/use-snapshot.svelte';

type Actions = FormAction[] | null | undefined;
export type ShownAction = { action: FormAction; state: RecordActionState };

// A repeater's and a builder's items show no action, so their fields read the form's own store.
export const FORM_STORE = Symbol('halogen-form-store');

const contextStore = () => getContext<FormStore | undefined>(FORM_STORE);

// Whether `holds` of the form around the field, if it has one.
function useFormHolds(holds: (store: FormStore) => boolean): Current<boolean> {
    const store = contextStore();
    return store ? useFormSelector(store, () => holds(store)) : { current: false };
}

export function useIsViewPage(): Current<boolean> {
    return useFormHolds((store) => store.getSnapshot().operation === 'view');
}

// The input then has a box.
export function useHasAffixActions(...actions: (() => Actions)[]): Current<boolean> {
    return useFormHolds((store) => actions.some((list) => list()?.some((action) => store.actionState(action))));
}

// Those that the form shows, each with its state.
export function useShownActions(store: FormStore, actions: () => Actions): Current<ShownAction[]> {
    const states = useFormSelector(store, () => (actions() ?? []).map((action) => store.actionState(action)));
    return {
        get current() {
            return (actions() ?? []).flatMap((action, index) => {
                const state = states.current[index];
                return state ? [{ action, state }] : [];
            });
        },
    };
}

// Those of the form around the field. A field outside a form, such as a filter's, has none.
export function useFormActions(actions: () => Actions): { store?: FormStore; shown: Current<ShownAction[]> } {
    const store = contextStore();
    return { store, shown: store ? useShownActions(store, actions) : { current: [] } };
}
