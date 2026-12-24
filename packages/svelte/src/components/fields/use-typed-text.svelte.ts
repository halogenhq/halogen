import type { FormDataConvertible } from '@inertiajs/core';

// As the user typed it, until a value that the input didn't write, such as a reset one, replaces it, which shows as
// `shownOf` writes it.
export function useTypedText<Shown>(value: () => FormDataConvertible, shownOf: (value: FormDataConvertible) => Shown) {
    let typed = $state.raw<{ shown: Shown; written: FormDataConvertible }>();
    const current = $derived(typed && Object.is(typed.written, value()) ? typed.shown : shownOf(value()));
    return {
        get current() {
            return current;
        },
        write: (shown: Shown, written: FormDataConvertible) => {
            typed = { shown, written };
        },
    };
}
