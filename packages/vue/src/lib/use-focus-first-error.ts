import { toValue, watch, type MaybeRefOrGetter } from 'vue';

// Moves the focus to the first invalid control, in the order that the page shows them, once a request that checks the
// form ends with errors, so that the user lands on the error and hears it described.
export function useFocusFirstError(
    container: MaybeRefOrGetter<HTMLElement | null>,
    pending: MaybeRefOrGetter<boolean>,
    failed: MaybeRefOrGetter<boolean>,
) {
    watch(
        () => toValue(pending),
        (isPending, wasPending) => {
            if (isPending || !wasPending || !toValue(failed)) return;
            // A field marks its control, or with a group such as a radio's, each of its controls, `aria-invalid`. A
            // hidden or disabled one doesn't take the focus, so the next is tried.
            for (const control of toValue(container)?.querySelectorAll<HTMLElement>('[aria-invalid="true"]') ?? []) {
                control.focus();
                if (document.activeElement === control) return;
            }
        },
        { flush: 'post' },
    );
}
