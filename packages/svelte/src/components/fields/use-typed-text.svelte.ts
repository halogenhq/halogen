import type { FormDataConvertible } from '@inertiajs/core';

// As the user typed it, until a value that the input didn't write, such as a reset one, replaces it, which shows as
// `shownOf` writes it. So does another `unit`, such as the amount's currency.
export function useTypedText<Shown>(
    value: () => FormDataConvertible,
    shownOf: (value: FormDataConvertible) => Shown,
    unit: () => unknown = () => null,
) {
    let typed = $state.raw<{ shown: Shown; written: FormDataConvertible; unit: unknown }>();
    const isTyped = $derived(!!typed && Object.is(typed.written, value()) && typed.unit === unit());
    const current = $derived(typed && isTyped ? typed.shown : shownOf(value()));
    return {
        get current() {
            return current;
        },
        write: (shown: Shown, written: FormDataConvertible) => {
            typed = { shown, written, unit: unit() };
        },
    };
}
