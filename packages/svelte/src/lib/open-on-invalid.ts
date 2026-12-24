import { tick } from 'svelte';
import type { Attachment } from 'svelte/attachments';

// The control that the server refused and that shows at the next draw.
let refused: Element | null = null;

const passes = (control: HTMLInputElement) => control.validity?.valid !== false;

// Whether to open what hides the control. `focusError` goes on to the next field that the server refused while the
// first one's part opens, which leaves the next one's closed.
export function mayReveal(control: HTMLInputElement) {
    return !passes(control) || refused === null || refused === control;
}

// Focuses the control once Svelte has drawn what hid it: the browser and `focusError` tried before. The browser reports
// one that fails its validation again, and one that the server refused only takes the focus.
export function focusRevealed(control: HTMLInputElement) {
    if (!passes(control)) {
        void tick().then(() => control.reportValidity());
        return;
    }
    refused = control;
    void tick().then(() => {
        refused = null;
        control.focus();
    });
}

// Opens what hides a control that fails the browser's validation, or that the server refused. `invalid` doesn't bubble,
// so it is caught on the way down, and `open` answers whether it had to open.
export function openOnInvalid(open: (control: Element) => boolean): Attachment<HTMLElement> {
    return (root) => {
        const reveal = (event: Event) => {
            const control = event.target as HTMLInputElement;
            if (!mayReveal(control) || !open(control)) return;
            if (passes(control) || firstInvalid(control.form) === control) focusRevealed(control);
        };
        root.addEventListener('invalid', reveal, true);
        return () => root.removeEventListener('invalid', reveal, true);
    };
}

function firstInvalid(form: HTMLFormElement | null | undefined) {
    return [...(form?.elements ?? [])].find((field) => field.localName !== 'fieldset' && field.matches(':invalid'));
}
