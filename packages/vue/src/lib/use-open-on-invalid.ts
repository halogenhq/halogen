import { nextTick, watchPostEffect } from 'vue';

// Opens what hides a control that fails the browser's validation. `invalid` doesn't bubble, so it is caught on the way
// down, and `open` answers whether it had to open. The browser focuses the first control that it reports as the events
// end, before Vue draws, so a hidden one is reported again once it shows.
export function useOpenOnInvalid(root: () => HTMLElement | null | undefined, open: (control: Element) => boolean) {
    watchPostEffect((onCleanup) => {
        const element = root();
        if (!element) return;
        const reveal = (event: Event) => {
            const control = event.target as HTMLInputElement;
            if (!open(control) || firstInvalid(control.form) !== control) return;
            void nextTick(() => control.reportValidity());
        };
        element.addEventListener('invalid', reveal, true);
        onCleanup(() => element.removeEventListener('invalid', reveal, true));
    });
}

function firstInvalid(form: HTMLFormElement | null | undefined) {
    return [...(form?.elements ?? [])].find((field) => field.localName !== 'fieldset' && field.matches(':invalid'));
}
