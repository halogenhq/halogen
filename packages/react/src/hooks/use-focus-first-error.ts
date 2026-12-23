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

// Focuses the first invalid control past the field of `after`, and from the top when none is. The `invalid` event that
// the browser's own validation sends opens the tabs, the sections and the items around it.
export function focusError(container: HTMLElement, after?: Element | null) {
    const controls = [...container.querySelectorAll<HTMLElement>('[aria-invalid="true"]')];
    const field = after?.closest('[data-halogen-field]');
    const next = controls.findIndex(
        (control) =>
            !after ||
            (after.compareDocumentPosition(control) & Node.DOCUMENT_POSITION_FOLLOWING &&
                (!field || control.closest('[data-halogen-field]') !== field)),
    );
    // A field marks its control, or with a group such as a radio's, each of its controls, `aria-invalid`. One that a
    // condition hides is disabled, and one that doesn't take the focus gives it to the next.
    for (const control of [...controls.slice(Math.max(next, 0)), ...controls.slice(0, Math.max(next, 0))]) {
        if (control.matches(':disabled')) continue;
        control.dispatchEvent(new Event('invalid'));
        control.focus();
        if (document.activeElement === control) return;
    }
}
