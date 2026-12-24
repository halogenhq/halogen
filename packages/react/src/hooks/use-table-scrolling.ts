import { useEffect, useLayoutEffect, type RefObject } from 'react';

// How a list's table scrolls: sideways in its box, under its pinned columns and their shadows, and down the page under
// its header, which stays in view.

type TableRef = RefObject<HTMLTableElement | null>;

// The registry's table scrolls in the container that it wraps itself in.
const boxOf = (table: TableRef) => table.current?.parentElement ?? null;

// Each pinned column sticks after the widths of those before it, which the box's `--pin-start-<index>` and
// `--pin-end-<index>` hold. The columns size to their content, so their widths are only known once they render. `key`
// names the pinned columns, whose change measures them anew.
export function usePinnedOffsets(table: TableRef, key: string) {
    useLayoutEffect(() => {
        const box = boxOf(table);
        if (!box) return;
        const measure = () => {
            const moved: [name: string, offset: number][] = [];
            for (const side of ['start', 'end'] as const) {
                // In the header's order rather than the document's, where a column outside a group heads the row above.
                const heads = [...box.querySelectorAll<HTMLElement>(`thead th[data-pinned="${side}"]`)].sort(
                    (a, b) => Number(a.dataset.pinIndex) - Number(b.dataset.pinIndex),
                );
                if (side === 'end') heads.reverse();
                let offset = 0;
                for (const head of heads) {
                    const { insetInlineStart, insetInlineEnd } = getComputedStyle(head);
                    const current = Number.parseFloat(side === 'start' ? insetInlineStart : insetInlineEnd);
                    const isInPlace = Math.abs(current - offset) < 0.1;
                    if (!isInPlace) moved.push([`--pin-${side}-${head.dataset.pinIndex}`, offset]);
                    offset += head.getBoundingClientRect().width;
                }
            }
            // Every cell inherits an offset, so a write styles and lays out the whole table again: all are read before
            // any is written, and a column that is in its place writes nothing.
            for (const [name, offset] of moved) box.style.setProperty(name, `${offset}px`);
        };
        // In the next frame: in WebKit an offset can change the table's height, an error inside the observer's own callback.
        let frame = 0;
        const observer = new ResizeObserver(() => {
            frame ||= requestAnimationFrame(() => {
                frame = 0;
                measure();
            });
        });
        observer.observe(box);
        if (box.firstElementChild) observer.observe(box.firstElementChild);
        for (const head of box.querySelectorAll('thead th[data-pinned]')) observer.observe(head);
        measure();
        return () => {
            cancelAnimationFrame(frame);
            observer.disconnect();
        };
    }, [table, key]);
}

// The least width that a table takes from its title for, in rem: about 35 characters, since a title is what people scan.
const TITLE_LEAST = 17;

// Makes a table that would scroll fit its box where it can: the gaps between the columns narrow first, by `data-tight`,
// and then the record's title gives way, by the box's `--title-measure`. A table still too wide scrolls under its pinned
// columns, and its rows' actions stay whole. `key` names what the width comes from, whose change measures it anew, as the
// first action to show (`hasActions`) does. That is before the paint. Later only a box of another width changes either: a
// cell whose control or value comes late makes the table scroll, since a word on the screen may be under the pointer.
export function useTableFit(table: TableRef, key: string, hasActions: boolean) {
    useLayoutEffect(() => {
        const element = table.current;
        const box = boxOf(table);
        if (!element || !box) return;
        const excess = () => box.scrollWidth - box.clientWidth;
        const fit = () => {
            box.style.removeProperty('--title-measure');
            element.removeAttribute('data-tight');
            if (excess() <= 0) return;
            element.setAttribute('data-tight', '');
            const over = excess();
            const title = element.querySelector<HTMLElement>('[data-title-measure]');
            if (over <= 0 || !title) return;
            const least = TITLE_LEAST * Number.parseFloat(getComputedStyle(document.documentElement).fontSize || '16');
            // A narrow box's own measure may be less.
            if (title.offsetWidth > least) {
                box.style.setProperty('--title-measure', `${Math.max(least, title.offsetWidth - over)}px`);
            }
        };
        let width = box.clientWidth;
        const observer = new ResizeObserver(() => {
            if (box.clientWidth === width) return;
            width = box.clientWidth;
            fit();
        });
        observer.observe(box);
        fit();
        return () => observer.disconnect();
    }, [table, key, hasActions]);
}

// A sticky header sticks within its nearest scrolling box, which the box is, so the header moves down by as much as the
// table's top has gone under the page's top bar, and no further than the table's last row: its cells read the offset from
// `--table-head-offset`. The selection's bar, which `cover` holds, lies over the header from the end of its checkbox's
// cell, and stands on its last row, the columns' names.
export function useStickyHeader(
    table: TableRef,
    head: RefObject<HTMLTableSectionElement | null>,
    cover: RefObject<HTMLElement | null>,
) {
    useEffect(() => {
        const box = boxOf(table);
        const header = head.current;
        if (!box || !header) return;
        const bar = box.closest('main')?.querySelector<HTMLElement>(':scope > header');
        let frame = 0;
        const update = () => {
            frame = 0;
            const top = bar?.getBoundingClientRect().bottom ?? 0;
            const bounds = box.getBoundingClientRect();
            const height = header.offsetHeight;
            const offset = Math.max(0, Math.min(top - bounds.top, bounds.height - height));
            const names = header.rows[header.rows.length - 1]?.offsetHeight ?? height;
            const checkbox = header.querySelector('[data-select-head]')?.getBoundingClientRect();
            const isRtl = getComputedStyle(box).direction === 'rtl';
            const start = !checkbox ? 0 : isRtl ? bounds.right - checkbox.left : checkbox.right - bounds.left;
            header.style.setProperty('--table-head-offset', `${offset}px`);
            if (!cover.current) return;
            cover.current.style.setProperty('--table-head-offset', `${offset}px`);
            cover.current.style.setProperty('--table-head-top', `${height - names}px`);
            cover.current.style.setProperty('--table-head-height', `${height}px`);
            cover.current.style.setProperty('--table-head-start', `${start}px`);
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
        const observer = new ResizeObserver(schedule);
        observer.observe(header);
        update();
        return () => {
            observer.disconnect();
            cancelAnimationFrame(frame);
            window.removeEventListener('scroll', schedule, { capture: true });
            window.removeEventListener('resize', schedule);
        };
    }, [table, head, cover]);
}

export function useScrollEdges(frame: RefObject<HTMLElement | null>, table: TableRef) {
    useEffect(() => watchScrollEdges(frame.current, boxOf(table)), [frame, table]);
}

// `data-scrolled-start` and `data-scrolled-end` on `frame` show the shadows over the edges that `box` scrolls content
// past. The scroll position is negative from the start in a right-to-left page.
export function watchScrollEdges(frame: HTMLElement | null, box: HTMLElement | null): (() => void) | undefined {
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
