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
        if (!failed) return;
        // A field marks its control, or with a group such as a radio's, each of its controls, `aria-invalid`. A
        // hidden or disabled one doesn't take the focus, so the next is tried.
        for (const control of container.current?.querySelectorAll<HTMLElement>('[aria-invalid="true"]') ?? []) {
            control.focus();
            if (document.activeElement === control) return;
        }
    }, [container, pending, failed]);
}
