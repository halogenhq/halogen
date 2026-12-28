/** @module @internal */

type Sparkline = { points: number[]; min: number; max: number; last: number };

// The line of `value`, an array of numbers, or null where there is none to draw.
export function sparkline(value: unknown): Sparkline | null {
    if (!Array.isArray(value)) return null;
    const points = value.filter((point): point is number => typeof point === 'number' && Number.isFinite(point));
    if (points.length === 0) return null;
    return { points, min: Math.min(...points), max: Math.max(...points), last: points[points.length - 1] };
}
