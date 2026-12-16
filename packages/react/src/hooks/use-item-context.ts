import type { FormStore } from '@halogenhq/core';
import { useMemo } from 'react';
import type { FormContext } from '@/components/form/form-field';

// The context of a form nested in another's: a list's item, or a related record. `idPrefix` starts the ids of its
// controls, such as `members.0.`, and `fieldPath` the paths of its fields.
export function useItemContext(
    context: FormContext,
    item: FormStore,
    idPrefix: string,
    fieldPath: string,
    operation = context.operation,
): FormContext {
    return useMemo(
        () => ({ ...context, store: item, operation, idPrefix, fieldPath, nested: true, fused: false }),
        [context, item, operation, idPrefix, fieldPath],
    );
}
