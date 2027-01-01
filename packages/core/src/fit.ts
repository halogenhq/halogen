/** @module @internal */

// `@halogenhq/core/fit`: how many controls of a toolbar fit its row, and what they leave a page's title.

// `reserve` keeps room for the "More" button once some control doesn't fit. `available` is a whole number of pixels,
// which a row as wide as its controls can round below them.
export function fittingCount(widths: number[], available: number, gap: number, reserve: number): number {
    const total = widths.reduce((sum, width) => sum + width, 0) + gap * Math.max(0, widths.length - 1);
    if (total < available + 1) return widths.length;
    // A permanent menu has already taken its gap out of the available width.
    let used = reserve || -gap;
    let count = 0;
    for (const width of widths) {
        if (used + gap + width > available) break;
        used += gap + width;
        count++;
    }
    return count;
}

// What the row takes of `room`, which a page's header leaves it beside a long title.
export function takenWidth(widths: number[], room: number, gap: number, more: number, isAlwaysMore: boolean): number {
    const menu = more + gap;
    const count = fittingCount(widths, room - (isAlwaysMore ? menu : 0), gap, isAlwaysMore ? 0 : more);
    const taken = widths.slice(0, count).reduce((sum, width) => sum + width + gap, 0);
    return Math.max(0, taken + (isAlwaysMore || count < widths.length ? menu : 0) - gap);
}

// What the main action of `toolbar` takes with its whole label, where a phone's bar stretches or cuts it.
export function primaryWidth(toolbar: HTMLElement): number {
    const primary = toolbar.querySelector<HTMLElement>(':scope > [data-toolbar-primary]');
    if (!primary) return 0;
    primary.style.flex = 'none';
    const { width } = primary.getBoundingClientRect();
    primary.style.flex = '';
    return width;
}

// The share of the title's line that the actions keep beside a long title.
const ACTIONS_SHARE = 0.3;
// The most of the line that the header's grid gives them.
const MOST_ACTIONS_SHARE = 0.7;

// Keeps for the actions of a page's header only what their `toolbar` takes of their share, so that the title has the
// rest. The share follows the row's width and never the title, so the links beside the toolbar keep their place.
export function fitActions(cell: HTMLElement, toolbar: HTMLElement, taken: (room: number) => number) {
    const row = cell.parentElement!;
    const gap = Number.parseFloat(getComputedStyle(cell).columnGap) || 0;
    // An action's open dialog is among them, in the top layer.
    const beside = [...cell.children]
        .filter((child) => child !== toolbar && !child.hasAttribute('popover'))
        .map((child) => child.getBoundingClientRect().width)
        .reduce((sum, width) => sum + (width && width + gap), 0);
    const own = taken(row.clientWidth * ACTIONS_SHARE - beside);
    // A pixel more, since the toolbar reads its room in whole pixels.
    row.style.setProperty('--actions-width', `${Math.ceil(beside + own) + 1}px`);
    row.style.setProperty('--toolbar-width', `${Math.ceil(own)}px`);
    // The main action's label ends in an ellipsis before its button reaches the title.
    const main = toolbar.querySelector(':scope > [data-toolbar-primary]')?.getBoundingClientRect().width ?? 0;
    const others = beside + taken(-Infinity) - main;
    row.style.setProperty('--primary-width', `${Math.floor(row.clientWidth * MOST_ACTIONS_SHARE - others)}px`);
}
