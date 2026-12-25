import { focusError } from '@halogenhq/core/form-control';
import { useEffect, useRef, type RefObject } from 'react';

// Moves the focus to the first invalid control, in the order that the page shows them, once a request that checks the
// form ends with errors, so that the user lands on the error and hears it described.
export function useFocusFirstError(container: RefObject<HTMLElement | null>, pending: boolean, failed: boolean) {
    const submitting = useRef(false);

    useEffect(() => {
        if (pending) {
            submitting.current = true;
            return;
        }
        if (!submitting.current) return;
        submitting.current = false;
        // A tab or a section opens with `flushSync`, which React refuses while it runs its effects.
        if (failed) queueMicrotask(() => container.current && focusError(container.current));
    }, [container, pending, failed]);
}
