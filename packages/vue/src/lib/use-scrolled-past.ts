import { readonly, ref, toValue, watchPostEffect, type MaybeRefOrGetter, type Ref } from 'vue';

// Whether `node` has left the window over the top bar, which covers it before the window's edge does.
export function useScrolledPast(node: MaybeRefOrGetter<Element | null>): Readonly<Ref<boolean>> {
    const isPast = ref(false);
    watchPostEffect((onCleanup) => {
        const element = toValue(node);
        if (!element) return;
        const bar = document.querySelector<HTMLElement>('[data-halogen-topbar]')?.offsetHeight ?? 0;
        const observer = new IntersectionObserver(
            (entries) => {
                const { isIntersecting, boundingClientRect } = entries.at(-1)!;
                // One that a slow visit hides has no box, and one below the window hasn't left it.
                isPast.value = !isIntersecting && boundingClientRect.height > 0 && boundingClientRect.top < bar;
            },
            { rootMargin: `-${bar}px 0px 0px` },
        );
        observer.observe(element);
        onCleanup(() => {
            observer.disconnect();
            isPast.value = false;
        });
    });
    return readonly(isPast);
}
