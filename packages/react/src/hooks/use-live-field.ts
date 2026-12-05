import type { FormDataConvertible } from '@inertiajs/core';
import type { FormStore } from '@/lib/form-store';
import type { FormField } from '@/types';

/**
 * The `onChange` and `onBlur` of a field's control, which write its value into the store. A live field also sends the
 * form's state for its `after_state_updated` (`store.updateState`), as its `live` says: as its value changes, once the
 * user leaves it after changing it, or once its value has stopped changing for `debounce` milliseconds. The store
 * keeps the change that waits, so that a save sends it first.
 */
export function useLiveField(store: FormStore, field: FormField) {
    const { live, name } = field;
    const update = live && store.updateState;
    return {
        onChange: (value: FormDataConvertible) => {
            store.setValue(name, value);
            if (update) update(name, live.onBlur ? Infinity : live.debounce || undefined);
        },
        onBlur: update && live.onBlur ? () => store.flushState?.(name) : undefined,
    };
}
