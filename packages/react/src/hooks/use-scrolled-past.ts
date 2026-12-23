import { useCallback, useState } from 'react';

// Whether what takes the ref has left the window over the top bar, which covers it before the window's edge does.
export function useScrolledPast(): [boolean, (node: Element | null) => (() => void) | undefined] {
    const [isPast, setPast] = useState(false);
    const ref = useCallback((node: Element | null) => {
        if (!node) return;
        const bar = document.querySelector<HTMLElement>('[data-halogen-topbar]')?.offsetHeight ?? 0;
        const observer = new IntersectionObserver(
            (entries) => {
                const { isIntersecting, boundingClientRect } = entries.at(-1)!;
                // One that a slow visit hides has no box, and one below the window hasn't left it.
                setPast(!isIntersecting && boundingClientRect.height > 0 && boundingClientRect.top < bar);
            },
            { rootMargin: `-${bar}px 0px 0px` },
        );
        observer.observe(node);
        return () => {
            observer.disconnect();
            setPast(false);
        };
    }, []);
    return [isPast, ref];
}
