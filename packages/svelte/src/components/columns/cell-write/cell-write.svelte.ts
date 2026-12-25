import type { CellWrite } from '@halogenhq/core/table';
import type { FormDataConvertible } from '@inertiajs/core';

// Clears the error of the last write as it sends another.
export function useCellWrite(write: () => CellWrite | null | undefined) {
    let error = $state<string>();
    return {
        get error() {
            return error;
        },
        get disabled() {
            return !write();
        },
        save: (value: FormDataConvertible) => {
            const send = write();
            if (!send) return;
            error = undefined;
            send(value, (message) => (error = message));
        },
    };
}
