import type { Current } from '@/lib/use-snapshot.svelte';

// Whether `node` has left the window over the top bar, which covers it before the window's edge does.
export function useScrolledPast(node: () => Element | null | undefined): Current<boolean> {
    let isPast = $state(false);
    $effect(() => {
        const element = node();
        if (!element) return;
        const bar = document.querySelector<HTMLElement>('[data-halogen-topbar]')?.offsetHeight ?? 0;
        const observer = new IntersectionObserver(
            (entries) => {
                const { isIntersecting, boundingClientRect } = entries.at(-1)!;
                // One that a slow visit hides has no box, and one below the window hasn't left it.
                isPast = !isIntersecting && boundingClientRect.height > 0 && boundingClientRect.top < bar;
            },
            { rootMargin: `-${bar}px 0px 0px` },
        );
        observer.observe(element);
        return () => {
            observer.disconnect();
            isPast = false;
        };
    });
    return {
        get current() {
            return isPast;
        },
    };
}
