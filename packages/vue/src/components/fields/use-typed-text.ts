import type { FormDataConvertible } from '@inertiajs/core';
import { shallowRef, watch } from 'vue';

// As the user typed it, until a value that the input didn't write, such as a reset one, replaces it, which shows as
// `shownOf` writes it. So does another `unit`, such as the amount's currency.
export function useTypedText<Shown>(
    value: () => FormDataConvertible,
    shownOf: (value: FormDataConvertible) => Shown,
    unit: () => unknown = () => null,
) {
    const text = shallowRef(shownOf(value()));
    let last = value();
    watch(value, (next) => {
        if (next === last) return;
        last = next;
        text.value = shownOf(next);
    });
    watch(unit, () => {
        last = value();
        text.value = shownOf(last);
    });
    return {
        text,
        write: (next: Shown, written: FormDataConvertible) => {
            text.value = next;
            last = written;
        },
    };
}
