import { on } from 'svelte/events';

// A finger's press beside a control goes to the control, unless the element under it has listeners of its own. Svelte's
// `onclick` leaves them on the root, so a row or a card adds its own.
export function presses(listen: (event: MouseEvent) => void) {
    return (element: HTMLElement) => {
        const offs = (['mousedown', 'mouseup', 'click'] as const).map((type) => on(element, type, listen));
        return () => offs.forEach((off) => off());
    };
}
