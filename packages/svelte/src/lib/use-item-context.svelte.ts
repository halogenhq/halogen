import type { FormStore, Operation } from '@halogenhq/core';
import type { FormContext } from '@/components/form/form-field';
import { provideHostForm } from '@/lib/use-form-context';
import type { Current } from '@/lib/use-snapshot.svelte';

type Nested = {
    // Starts the ids of the form's controls, such as `members.0.`.
    idPrefix: string;
    // Starts the paths of its fields.
    fieldPath: string;
    operation?: Operation;
};

// The context of a form nested in another's: a list's item, or a related record.
export function useItemContext(
    context: () => FormContext,
    store: FormStore,
    nested: () => Nested,
): Current<FormContext> {
    provideHostForm(store);
    const current = $derived.by(() => {
        const around = context();
        const { idPrefix, fieldPath, operation = around.operation } = nested();
        return { ...around, store, operation, idPrefix, fieldPath, nested: true, fused: false };
    });
    return {
        get current() {
            return current;
        },
    };
}
