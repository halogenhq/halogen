// `data-scrolled-start` and `data-scrolled-end` on `frame` show the shadows over the edges that `box` scrolls content
// past. The scroll position is negative from the start in a right-to-left page.
/** @internal */
export function watchScrollEdges(
    frame: HTMLElement | null | undefined,
    box: HTMLElement | null | undefined,
): (() => void) | undefined {
    if (!frame || !box) return undefined;
    const update = () => {
        const scrolled = Math.abs(box.scrollLeft);
        frame.toggleAttribute('data-scrolled-start', scrolled > 0);
        frame.toggleAttribute('data-scrolled-end', scrolled + box.clientWidth < box.scrollWidth - 1);
    };
    const observer = new ResizeObserver(update);
    observer.observe(box);
    if (box.firstElementChild) observer.observe(box.firstElementChild);
    box.addEventListener('scroll', update, { passive: true });
    update();
    return () => {
        observer.disconnect();
        box.removeEventListener('scroll', update);
    };
}
