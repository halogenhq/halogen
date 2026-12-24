import type { ComponentPublicInstance } from 'vue';

// The element that a template ref on a component draws. A component that passes a slot on draws a fragment, whose own
// node is an empty text before its element.
export function elementOf(drawn: ComponentPublicInstance | Element | null | undefined): HTMLElement | null {
    if (!drawn) return null;
    const node = ('$el' in drawn ? drawn.$el : drawn) as Element | CharacterData | null;
    return (node instanceof Element ? node : (node?.nextElementSibling ?? null)) as HTMLElement | null;
}
