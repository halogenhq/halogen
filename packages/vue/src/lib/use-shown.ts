import { ref, toValue, watchPostEffect, type MaybeRefOrGetter, type Ref } from 'vue';

// Whether the element displays, as its container's width decides, which only the browser knows.
export function useShown(element: MaybeRefOrGetter<HTMLElement | null>): Ref<boolean> {
    const shown = ref(true);
    watchPostEffect((onCleanup) => {
        const watched = toValue(element);
        const box = watched?.parentElement;
        if (!watched || !box) return;
        const observer = new ResizeObserver(() => (shown.value = getComputedStyle(watched).display !== 'none'));
        observer.observe(box);
        onCleanup(() => observer.disconnect());
    });
    return shown;
}
