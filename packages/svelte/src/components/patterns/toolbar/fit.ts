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
