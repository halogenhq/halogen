import { computed, inject, onUnmounted, shallowRef, toValue, watch } from 'vue';
import type { ComputedRef, InjectionKey, MaybeRefOrGetter, ShallowRef } from 'vue';

// What the panel's header shows of its owner.
// On a phone, an `isSheet` owner rises from the bottom, with the page's bar above it, and any other fills the window.
export type Heading = { title: string; description?: string; isSheet?: boolean };

export type Place = {
    opened: ShallowRef<(Heading & { id: string }) | null>;
    // The open panel, docked or over the page.
    panel: ShallowRef<HTMLElement | null>;
    // Where the open panel draws its content.
    target: ShallowRef<HTMLElement | null>;
    // Where its owner draws its own buttons in the header, beside Close.
    tools: ShallowRef<HTMLElement | null>;
    // Whether a write that the owner sends keeps the panel over the page it lands on.
    isHeld: boolean;
};

export const SIDE_PANEL: InjectionKey<Place> = Symbol('halogen-side-panel');

export const newPlace = (): Place => ({
    opened: shallowRef(null),
    panel: shallowRef(null),
    target: shallowRef(null),
    tools: shallowRef(null),
    isHeld: false,
});

// The side panel of the owner `id`, headed by `heading`: whether it has the place, and where its content and its own
// buttons go, by a `<Teleport>` each, so that they keep their owner's state and props. Opening it closes the other one.
// Outside the panel's layout, as in a test of one component, it stays closed.
export function useSidePanel(id: string, heading: MaybeRefOrGetter<Heading>) {
    const place = inject(SIDE_PANEL, null);
    const { opened, target, tools } = place ?? newPlace();
    const isOpen = computed(() => opened.value?.id === id);
    const open = () => {
        if (place) opened.value = { id, ...toValue(heading) };
    };
    const close = () => void (opened.value = null);
    // The header follows its owner, such as a conversation that a first message titles.
    watch(
        () => [toValue(heading).title, toValue(heading).description],
        () => {
            if (isOpen.value) open();
        },
    );
    // A page that leaves takes its panel with it.
    onUnmounted(() => {
        if (isOpen.value) close();
    });
    return {
        isOpen,
        open,
        close,
        // Whether the focus is in the open panel, its header included.
        hasFocus: () => isOpen.value && !!target.value?.parentElement?.contains(document.activeElement),
        target: computed(() => (isOpen.value ? target.value : null)),
        // Buttons of its own in the header, beside Close.
        tools: computed(() => (isOpen.value ? tools.value : null)),
    };
}

// The callbacks of a write that starts in the panel, whose page shows behind it, so that the user goes on there.
export function useHeldSidePanel() {
    const place = inject(SIDE_PANEL, null);
    const set = (isHeld: boolean) => {
        if (place) place.isHeld = isHeld;
    };
    return { hold: () => set(true), release: () => set(false) };
}

// Whether the panel of the owner `id` has the place, for a control that opens it, such as a button in another bar, or
// any owner's without one.
export function useIsSidePanelOpen(id?: string): ComputedRef<boolean> {
    const place = inject(SIDE_PANEL, null);
    return computed(() => {
        const opened = place?.opened.value ?? null;
        return opened !== null && (id === undefined || opened.id === id);
    });
}
