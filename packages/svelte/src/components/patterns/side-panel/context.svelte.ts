import { getContext, onDestroy, untrack } from 'svelte';
import type { Current } from '@/lib/use-snapshot.svelte';

// What the panel's header shows of its owner.
// On a phone, an `isSheet` owner rises from the bottom, with the page's bar above it, and any other fills the window.
export type Heading = { title: string; description?: string; isSheet?: boolean };

export const SIDE_PANEL = Symbol('halogen-side-panel');

export class Place {
    opened = $state.raw<(Heading & { id: string }) | null>(null);
    // The open panel, docked or over the page.
    panel = $state.raw<HTMLElement | null>(null);
    // Where the open panel draws its content.
    target = $state.raw<HTMLElement | null>(null);
    // Where its owner draws its own buttons in the header, beside Close.
    tools = $state.raw<HTMLElement | null>(null);
    // Whether a write that the owner sends keeps the panel over the page it lands on.
    isHeld = false;
}

const provided = () => getContext<Place | undefined>(SIDE_PANEL);

// The side panel of the owner `id`, headed by `heading`: whether it has the place, and where its content and its own
// buttons go, by a `Portal` each, so that they keep their owner's state and props. Opening it closes the other one.
// Outside the panel's layout, as in a test of one component, it stays closed.
export function useSidePanel(id: string, heading: () => Heading) {
    const place = provided();
    const isOpen = $derived(place?.opened?.id === id);
    const open = () => {
        if (place) place.opened = { id, ...heading() };
    };
    const close = () => {
        if (place) place.opened = null;
    };
    // The header follows its owner, such as a conversation that a first message titles.
    $effect(() => {
        const { title, description } = heading();
        untrack(() => {
            const opened = place?.opened;
            if (opened?.id === id && (opened.title !== title || opened.description !== description)) open();
        });
    });
    // A page that leaves takes its panel with it.
    onDestroy(() => {
        if (place?.opened?.id === id) close();
    });
    return {
        get isOpen() {
            return isOpen;
        },
        open,
        close,
        // Whether the focus is in the open panel, its header included.
        hasFocus: () => isOpen && !!place?.target?.parentElement?.contains(document.activeElement),
        get target() {
            return isOpen ? place!.target : null;
        },
        // Buttons of its own in the header, beside Close.
        get tools() {
            return isOpen ? place!.tools : null;
        },
    };
}

// The callbacks of a write that starts in the panel, whose page shows behind it, so that the user goes on there.
export function useHeldSidePanel() {
    const place = provided();
    const set = (isHeld: boolean) => {
        if (place) place.isHeld = isHeld;
    };
    return { hold: () => set(true), release: () => set(false) };
}

// Whether the panel of the owner `id` has the place, for a control that opens it, such as a button in another bar, or
// any owner's without one.
export function useIsSidePanelOpen(id?: string): Current<boolean> {
    const place = provided();
    return {
        get current() {
            const opened = place?.opened ?? null;
            return opened !== null && (id === undefined || opened.id === id);
        },
    };
}
