import { useEffect, useLayoutEffect, type RefObject } from 'react';

// How a list's table scrolls: sideways in its box, under its pinned columns and their shadows, and down the page under
// its header, which stays in view.

/**
 * Measures where each pinned column of the table in `box` sticks, the widths of the pinned columns before it on its
 * side, into the box's `--pin-start-<index>` and `--pin-end-<index>` properties. The columns size to their content, so
 * their widths are only known once they render: a `ResizeObserver` on the box, its table and the pinned headers
 * measures them again as any of them changes, and a box mounted anew, as the table is after a lazy part above it
 * loads, is measured as it mounts. `key` names the pinned columns, whose change measures them anew.
 */
export function usePinnedOffsets(box: HTMLDivElement | null, key: string) {
    useLayoutEffect(() => {
        if (!box) return;
        const measure = () => {
            for (const side of ['start', 'end'] as const) {
                // In the header's order rather than the document's, where a column outside a group heads the row above.
                const heads = [...box.querySelectorAll<HTMLElement>(`thead th[data-pinned="${side}"]`)].sort(
                    (a, b) => Number(a.dataset.pinIndex) - Number(b.dataset.pinIndex),
                );
                if (side === 'end') heads.reverse();
                let offset = 0;
                for (const head of heads) {
                    box.style.setProperty(`--pin-${side}-${head.dataset.pinIndex}`, `${offset}px`);
                    offset += head.getBoundingClientRect().width;
                }
            }
        };
        const observer = new ResizeObserver(measure);
        observer.observe(box);
        if (box.firstElementChild) observer.observe(box.firstElementChild);
        for (const head of box.querySelectorAll('thead th[data-pinned]')) observer.observe(head);
        measure();
        return () => observer.disconnect();
    }, [box, key]);
}

/**
 * Keeps the header of the table in `box` in view as the page scrolls past the table, under the page's sticky top bar,
 * while the table scrolls sideways in the box, which a sticky header can't do: a sticky element sticks within its
 * nearest scrolling box, which the box is. The header moves down by as much as the table's top has gone under the
 * bar, and no further than the table's last row.
 */
export function useStickyHeader(box: HTMLDivElement | null, head: RefObject<HTMLTableSectionElement | null>) {
    useEffect(() => {
        const header = head.current;
        if (!box || !header) return;
        const bar = box.closest('main')?.querySelector<HTMLElement>(':scope > header');
        let frame = 0;
        const update = () => {
            frame = 0;
            const top = bar ? bar.getBoundingClientRect().bottom : 0;
            const bounds = box.getBoundingClientRect();
            const offset = Math.max(0, Math.min(top - bounds.top, bounds.height - header.offsetHeight));
            header.style.setProperty('transform', offset > 0 ? `translateY(${offset}px)` : '');
        };
        const schedule = () => {
            frame ||= requestAnimationFrame(update);
        };
        // Any box that scrolls may move the table, so the capture of every scroll on the page.
        window.addEventListener('scroll', schedule, {
            capture: true,
            passive: true,
        });
        window.addEventListener('resize', schedule, { passive: true });
        update();
        return () => {
            cancelAnimationFrame(frame);
            window.removeEventListener('scroll', schedule, { capture: true });
            window.removeEventListener('resize', schedule);
        };
    }, [box, head]);
}

/**
 * Marks `frame` with `data-scrolled-start` while the table in `box` has columns scrolled out of view at its start, and
 * `data-scrolled-end` at its end, which show the shadows over the columns that scroll. A `ResizeObserver` on the box
 * and its table updates them as either changes, and a box mounted anew is measured as it mounts. The scroll position
 * is negative from the start in a right-to-left page.
 */
export function useScrollEdges(frame: RefObject<HTMLDivElement | null>, box: HTMLDivElement | null) {
    useEffect(() => {
        const edges = frame.current;
        if (!box || !edges) return;
        const update = () => {
            const scrolled = Math.abs(box.scrollLeft);
            edges.toggleAttribute('data-scrolled-start', scrolled > 0);
            edges.toggleAttribute('data-scrolled-end', scrolled + box.clientWidth < box.scrollWidth - 1);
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
    }, [box, frame]);
}
