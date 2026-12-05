import type { FormDataConvertible } from '@inertiajs/core';
import { useEffect, useRef } from 'react';
import type { FormStore } from '@/lib/form-store';
import type { FormField } from '@/types';

/**
 * The `onChange` and `onBlur` of a field's control, which write its value into the store. A live field also sends the
 * form's state for its `after_state_updated` (`store.updateState`), as its `live` says: as its value changes, once the
 * user leaves it after changing it, or once its value has stopped changing for `debounce` milliseconds.
 */
export function useLiveField(store: FormStore, field: FormField) {
    const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
    const changed = useRef(false);
    useEffect(() => () => clearTimeout(timer.current), []);
    const { live, name } = field;
    const update = live && store.updateState;
    return {
        onChange: (value: FormDataConvertible) => {
            store.setValue(name, value);
            if (!update) return;
            clearTimeout(timer.current);
            if (live.onBlur) {
                changed.current = true;
            } else if (live.debounce) {
                timer.current = setTimeout(() => update(name), live.debounce);
            } else {
                update(name);
            }
        },
        onBlur:
            update && live.onBlur
                ? () => {
                      if (!changed.current) return;
                      changed.current = false;
                      update(name);
                  }
                : undefined,
    };
}
