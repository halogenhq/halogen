import { validatesOnBlur, type FormField, type FormStore } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';

// A live field sends the form's state (`store.updateState`) as its `live` says, and the store keeps the change that
// waits, so that a save sends it first. A field with `liveValidation` asks the server to validate it as the user leaves
// it (`store.validateField`).
export function useLiveField(store: FormStore, field: FormField) {
    const { live, name } = field;
    const update = live && store.updateState;
    const validate = validatesOnBlur(field, store.operation) ? store.validateField : undefined;
    const flush = update && live.onBlur ? () => store.flushState?.(name) : undefined;
    return {
        onChange: (value: FormDataConvertible) => {
            store.setValue(name, value);
            if (update) update(name, live.onBlur ? Infinity : live.debounce || undefined);
        },
        onBlur:
            flush || validate
                ? () => {
                      flush?.();
                      validate?.(name);
                  }
                : undefined,
    };
}
