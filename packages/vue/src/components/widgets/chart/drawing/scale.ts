// The places of a chart's ticks and labels, by the rules of the React renderer's library, so that both renderers'
// charts read the same. Unovis draws the marks over them.

export type Size = { width: number; height: number };
export type Point = { x: number; y: number };
// In pixels, within the drawing.
export type Plot = Size & { left: number; top: number };
export type Tick = { value: number; text: string; at: number };
export type Measure = (text: string) => number;

// The height of a line of an axis's text.
export const LINE = 18;
export const TICK_GAP = 14;
// The axis of the categories, or the values, under the plot.
export const AXIS = 30;

// Without the last digits of a float, which would read as 0.30000000000000004.
const exact = (value: number) => Number(value.toPrecision(12));

// A step that is easy to read, as 10, 25 or 40, `wider` steps of its scale above the smallest that would do.
function niceStep(rough: number, isWhole: boolean, wider: number) {
    const digits = Math.floor(exact(Math.log10(rough))) + 1;
    const base = 10 ** digits;
    const scale = digits === 1 ? 0.1 : 0.05;
    const step = exact((Math.ceil(exact(rough / base / scale)) + wider) * scale * base);
    return isWhole ? Math.ceil(step) : step;
}

// `count` even values from `low` to `high`, which lie around 0, one of the values. What the axis has over goes past the
// highest one.
export function niceTicks([low, high]: [number, number], least: number, isWhole: boolean): number[] {
    // One on each side of 0.
    const count = low < 0 && high > 0 ? Math.max(least, 3) : least;
    if (low === high) return Array.from({ length: count }, (_, index) => index);
    const rough = (high - low) / (count - 1);
    for (let wider = 0; ; wider += 1) {
        const step = niceStep(rough, isWhole, wider);
        const below = Math.ceil(exact(-low / step));
        const spare = count - 1 - below - Math.ceil(exact(high / step));
        if (spare < 0) continue;
        const first = high > 0 ? -below : -below - spare;
        return Array.from({ length: count }, (_, index) => exact((first + index) * step));
    }
}

export function extentOf(values: number[]): [number, number] {
    return [Math.min(0, ...values), Math.max(0, ...values)];
}

// The ticks whose labels have room, from the last one back. The last label moves in where it would cross the edge.
export function shownTicks(
    ticks: Tick[],
    { length, gap, sizeOf }: { length: number; gap: number; sizeOf: (tick: Tick) => number },
): Tick[] {
    const sign = ticks.length > 1 && ticks[1].at < ticks[0].at ? -1 : 1;
    const start = sign > 0 ? 0 : length;
    let end = length - start;
    const shown: Tick[] = [];
    for (const [index, tick] of [...ticks.entries()].reverse()) {
        const half = sizeOf(tick) / 2;
        const over = index === ticks.length - 1 ? Math.max(0, sign * (tick.at - end) + half) : 0;
        const at = tick.at - sign * over;
        if (sign * (at - start) < half || sign * (end - at) < half) continue;
        end = at - sign * (half + gap);
        shown.unshift({ ...tick, at });
    }
    return shown;
}

// The text cut to `width`, with an ellipsis.
export function fitted(text: string, width: number, measure: Measure): string {
    if (measure(text) <= width) return text;
    const letters = [...text];
    while (letters.length > 0 && measure(`${letters.join('')}…`) > width) letters.pop();
    return `${letters.join('')}…`;
}

// Where a value lies between `from` and `to`, in pixels.
export function scaleOf([low, high]: [number, number], [from, to]: [number, number]) {
    return (value: number) => from + ((value - low) / (high - low)) * (to - from);
}

export function isWithin({ x, y }: Point, { left, top, width, height }: Plot): boolean {
    return x >= left && x <= left + width && y >= top && y <= top + height;
}

// `angle` turns clockwise from the top.
export function onCircle({ x, y }: Point, radius: number, angle: number): Point {
    return { x: x + radius * Math.sin(angle), y: y - radius * Math.cos(angle) };
}

// A label beside a circle grows away from it.
export function anchorBeside(x: number, center: number) {
    if (Math.abs(x - center) < 0.01) return 'middle';
    return x > center ? 'start' : 'end';
}
