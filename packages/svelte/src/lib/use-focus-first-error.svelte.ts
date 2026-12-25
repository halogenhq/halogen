import { focusError } from '@halogenhq/core/form-control';
import { untrack } from 'svelte';

// Moves the focus to the first invalid control, in the order that the page shows them, once a request that checks the
// form ends with errors, so that the user lands on the error and hears it described.
export function useFocusFirstError(
    container: () => HTMLElement | null | undefined,
    pending: () => boolean,
    failed: () => boolean,
) {
    let wasPending = untrack(pending);
    $effect(() => {
        const isPending = pending();
        const ended = wasPending && !isPending;
        wasPending = isPending;
        if (!ended) return;
        untrack(() => {
            const element = container();
            if (failed() && element) focusError(element);
        });
    });
}
