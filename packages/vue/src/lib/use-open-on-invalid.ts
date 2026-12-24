import { nextTick, watchPostEffect } from 'vue';

// The control that the server refused and that shows at the next draw.
let refused: Element | null = null;

const passes = (control: HTMLInputElement) => control.validity?.valid !== false;

// Whether to open what hides the control. `focusError` goes on to the next field that the server refused while the
// first one's part opens, which leaves the next one's closed.
export function mayReveal(control: HTMLInputElement) {
    return !passes(control) || refused === null || refused === control;
}

// Focuses the control once Vue has drawn what hid it: the browser and `focusError` tried before. The browser reports
// one that fails its validation again, and one that the server refused only takes the focus.
export function focusRevealed(control: HTMLInputElement) {
    if (!passes(control)) {
        void nextTick(() => control.reportValidity());
        return;
    }
    refused = control;
    void nextTick(() => {
        refused = null;
        control.focus();
    });
}

// Opens what hides a control that fails the browser's validation, or that the server refused. `invalid` doesn't bubble,
// so it is caught on the way down, and `open` answers whether it had to open.
export function useOpenOnInvalid(root: () => HTMLElement | null | undefined, open: (control: Element) => boolean) {
    watchPostEffect((onCleanup) => {
        const element = root();
        if (!element) return;
        const reveal = (event: Event) => {
            const control = event.target as HTMLInputElement;
            if (!mayReveal(control) || !open(control)) return;
            if (passes(control) || firstInvalid(control.form) === control) focusRevealed(control);
        };
        element.addEventListener('invalid', reveal, true);
        onCleanup(() => element.removeEventListener('invalid', reveal, true));
    });
}

function firstInvalid(form: HTMLFormElement | null | undefined) {
    return [...(form?.elements ?? [])].find((field) => field.localName !== 'fieldset' && field.matches(':invalid'));
}
