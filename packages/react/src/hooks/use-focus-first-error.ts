import { useEffect, useRef, type RefObject } from 'react';

/**
 * When a submit ends with errors, such as the server's 422, moves the focus to the first invalid control in
 * `container`, in the order the page shows them, so that the user lands on the error and hears it described.
 */
export function useFocusFirstError(
    container: RefObject<HTMLElement | null>,
    processing: boolean,
    errors: Record<string, string>,
) {
    const submitting = useRef(false);

    useEffect(() => {
        if (processing) {
            submitting.current = true;
            return;
        }
        if (!submitting.current) return;
        submitting.current = false;
        if (Object.keys(errors).length === 0) return;
        // A field marks its control, or with a group such as a radio's, each of its controls, `aria-invalid`. A
        // hidden or disabled one doesn't take the focus, so the next is tried.
        for (const control of container.current?.querySelectorAll<HTMLElement>('[aria-invalid="true"]') ?? []) {
            control.focus();
            if (document.activeElement === control) return;
        }
    }, [processing, errors]);
}
