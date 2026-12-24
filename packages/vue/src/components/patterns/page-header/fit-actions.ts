// The share of the title's line that the actions keep beside a long title.
const ACTIONS_SHARE = 0.3;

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
}
