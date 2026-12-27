import { PIN_END_OVERLAP } from './table-cells';

// How a list's table fits and scrolls: sideways in its box, the table's parent, under its pinned columns, and down the page
// under its header, which stays in view. Each watcher measures at once and returns how to stop.

// Each pinned column sticks after the widths of those before it, which the box's `--pin-start-<index>` and
// `--pin-end-<index>` hold. The columns size to their content, so their widths are only known once they render: other
// pinned columns need another watcher.
export function watchPinnedOffsets(box: HTMLElement): () => void {
    const measure = () => {
        const moved: [name: string, offset: number][] = [];
        for (const side of ['start', 'end'] as const) {
            // In the header's order rather than the document's, where a column outside a group heads the row above.
            const heads = [...box.querySelectorAll<HTMLElement>(`thead th[data-pinned="${side}"]`)].sort(
                (a, b) => Number(a.dataset.pinIndex) - Number(b.dataset.pinIndex),
            );
            if (side === 'end') heads.reverse();
            let offset = side === 'end' ? -PIN_END_OVERLAP : 0;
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
}

// The least width that a table takes from its title for, in rem: about 35 characters, since a title is what people scan.
const TITLE_LEAST = 17;

// Makes a table that would scroll fit its box where it can: the gaps between the columns narrow first, by `data-tight`,
// and then the record's title gives way, by the box's `--title-measure`. A table still too wide scrolls under its pinned
// columns, and its rows' actions stay whole. A renderer starts it anew, before the paint, with what the width comes from.
// While it runs, only a box of another width changes either: a cell whose control or value comes late makes the table
// scroll, since a word on the screen may be under the pointer.
export function watchTableFit(box: HTMLElement, table: HTMLElement): () => void {
    const excess = () => box.scrollWidth - box.clientWidth;
    const fit = () => {
        box.style.removeProperty('--title-measure');
        table.removeAttribute('data-tight');
        if (excess() <= 0) return;
        table.setAttribute('data-tight', '');
        const over = excess();
        const title = table.querySelector<HTMLElement>('[data-title-measure]');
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
}

// A sticky header sticks within its nearest scrolling box, which the box is, so the header moves down by as much as the
// table's top has gone under the page's top bar, and no further than the table's last row: its cells read the offset from
// `--table-head-offset`. The selection's bar, which `cover` returns while it shows, lies over the header from the end of
// its checkbox's cell.
export function watchStickyHeader(
    box: HTMLElement,
    header: HTMLElement,
    cover: () => HTMLElement | null | undefined,
): () => void {
    const topbar = box.closest('main')?.querySelector<HTMLElement>(':scope > header');
    let frame = 0;
    // The height that the rows know, which each write lays out again.
    let cleared = 0;
    const update = () => {
        frame = 0;
        const top = topbar?.getBoundingClientRect().bottom ?? 0;
        const bounds = box.getBoundingClientRect();
        const height = header.offsetHeight;
        const offset = Math.max(0, Math.min(top - bounds.top, bounds.height - height));
        const checkbox = header.querySelector('[data-select-head]')?.getBoundingClientRect();
        const isRtl = getComputedStyle(box).direction === 'rtl';
        const start = !checkbox ? 0 : isRtl ? bounds.right - checkbox.left : checkbox.right - bounds.left;
        header.style.setProperty('--table-head-offset', `${offset}px`);
        // What takes the focus scrolls clear of the header, and not only of the page's top bar.
        if (height !== cleared) box.style.setProperty('--table-head-height', `${height}px`);
        cleared = height;
        const bar = cover();
        if (!bar) return;
        bar.style.setProperty('--table-head-offset', `${offset}px`);
        bar.style.setProperty('--table-head-height', `${height}px`);
        bar.style.setProperty('--table-head-start', `${start}px`);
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
}
