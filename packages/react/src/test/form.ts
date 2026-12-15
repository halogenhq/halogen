import type { FormSnapshot, FormStore } from '@halogenhq/core';

// The form that a test rendered, with what it shows as the test reads it.
export function opened(store: FormStore) {
    return {
        store,
        get current(): FormSnapshot {
            return store.getSnapshot();
        },
    };
}
