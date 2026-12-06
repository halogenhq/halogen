import { validatesOnBlur, type FormField, type FormStore } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';

/**
 * The `onChange` and `onBlur` of a field's control, which write its value into the store. A live field also sends the
 * form's state for its `after_state_updated` (`store.updateState`), as its `live` says: as its value changes, once the
 * user leaves it after changing it, or once its value has stopped changing for `debounce` milliseconds. The store
 * keeps the change that waits, so that a save sends it first. A field with `liveValidation` asks the server to validate
 * it as the user leaves it (`store.validateField`), so that its error shows before the form is submitted.
 */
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
