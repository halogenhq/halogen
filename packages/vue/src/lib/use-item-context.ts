import type { FormStore, Operation } from '@halogenhq/core';
import { computed, type ComputedRef } from 'vue';
import type { FormContext } from '@/components/form/form-field';
import { provideHostForm } from '@/lib/use-form-context';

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
): ComputedRef<FormContext> {
    provideHostForm(store);
    return computed(() => {
        const around = context();
        const { idPrefix, fieldPath, operation = around.operation } = nested();
        return { ...around, store, operation, idPrefix, fieldPath, nested: true, fused: false };
    });
}
