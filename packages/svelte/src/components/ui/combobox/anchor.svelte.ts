import { createAttachmentKey } from 'svelte/attachments';

// The element that the list stands on: `<ComboboxChips {...anchor.props}>` gives it and
// `<ComboboxContent anchor={anchor.current}>` takes it.
export function useComboboxAnchor() {
    let current = $state<HTMLElement | null>(null);
    const props = {
        [createAttachmentKey()]: (element: HTMLElement) => {
            current = element;
            return () => (current = null);
        },
    };

    return {
        props,
        get current() {
            return current;
        },
    };
}
