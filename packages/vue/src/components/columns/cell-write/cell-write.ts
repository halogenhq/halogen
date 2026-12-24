import type { CellWrite } from '@halogenhq/core/table';
import type { FormDataConvertible } from '@inertiajs/core';
import { computed, shallowRef } from 'vue';

// Clears the error of the last write as it sends another.
export function useCellWrite(write: () => CellWrite | null | undefined) {
    const error = shallowRef<string>();
    const save = (value: FormDataConvertible) => {
        const send = write();
        if (!send) return;
        error.value = undefined;
        send(value, (message) => (error.value = message));
    };
    return { error, save, disabled: computed(() => !write()) };
}
