import { onBeforeUpdate, shallowRef, useSlots, type FunctionalComponent } from 'vue';

// The default slot, as the `children` that a `render` slot places. Drawn without props of its own, it wouldn't draw
// again with the component, whose new slot may hold values that nothing tracks.
export function useChildren(): FunctionalComponent {
    const slots = useSlots();
    const drawn = shallowRef(0);
    onBeforeUpdate(() => drawn.value++);
    return () => {
        void drawn.value;
        return slots.default?.();
    };
}
