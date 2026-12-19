// Marks a `sticky` bar with `data-stuck` while the bottom of the window holds it, and returns how to stop. The margin
// cuts the last pixel of a held bar; one that the page scrolls away leaves at the top instead.
export function watchStuck(bar: Element) {
    // A busy page can report several changes at once, oldest first.
    const observer = new IntersectionObserver(
        (entries) => {
            const { intersectionRatio, boundingClientRect, rootBounds } = entries.at(-1)!;
            const held = intersectionRatio < 1 && boundingClientRect.bottom > (rootBounds?.bottom ?? Infinity);
            bar.toggleAttribute('data-stuck', held);
        },
        { rootMargin: '0px 0px -1px', threshold: 1 },
    );
    observer.observe(bar);
    return () => observer.disconnect();
}
