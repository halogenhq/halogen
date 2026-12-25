<script module lang="ts">
    // The widest bar, in pixels, and the widest that says its total.
    const WIDEST = 64;
    const WIDEST_TOTAL = 56;
    const RADIUS = 4;
</script>

<script lang="ts">
    import { barPlaces, type CartesianLayout } from '@halogenhq/core/chart-layout';
    import type { CartesianShape } from '@halogenhq/core/chart-shape';
    import { Rect } from 'layerchart/svg';

    let {
        shape,
        layout,
        marks,
        withTotals,
    }: { shape: CartesianShape; layout: CartesianLayout; marks: string[]; withTotals: boolean } = $props();

    const isStacked = $derived(shape.stacked || withTotals);

    const bars = $derived.by(() => {
        const count = isStacked ? 1 : layout.series.length;
        const { width, step } = barPlaces(layout.band, count, withTotals ? WIDEST_TOTAL : WIDEST);
        // One that says its total is a pixel smaller on each side, which parts it from the next of its stack.
        const inset = withTotals ? 1 : 0;
        return shape.rows.flatMap((values) => {
            const { row } = values;
            const drawn = layout.series.flatMap(({ key, index, spans }) => {
                const span = spans[row];
                if (!span) return [];
                const [from, to] = [layout.valueAt(span.from), layout.valueAt(span.to)];
                return [{ key, index, start: Math.min(from, to), end: Math.max(from, to) }];
            });
            const first = Math.min(...drawn.map(({ start }) => start));
            const last = Math.max(...drawn.map(({ end }) => end));
            return drawn.map(({ key, index, start, end }) => {
                const middle = layout.categoryAt(row) + (isStacked ? 0 : (index - (count - 1) / 2) * step);
                const across = { at: middle - width / 2 + inset, size: Math.max(0, width - 2 * inset) };
                const along = { at: start + inset, size: Math.max(0, end - start - 2 * inset) };
                const [x, y] = shape.horizontal ? [along, across] : [across, along];
                return {
                    id: `${key}-${row}`,
                    x: x.at,
                    y: y.at,
                    width: x.size,
                    height: y.size,
                    fill: values.fill ?? marks[index],
                    fillOpacity: values.fillOpacity === undefined ? undefined : Number(values.fillOpacity),
                    corners: cornersOf(start === first, end === last, Math.min(x.size, y.size) / 2),
                };
            });
        });
    });

    // A stack is rounded at its two ends, and a bar beside others at every corner. They go clockwise from the top left.
    function cornersOf(isFirst: boolean, isLast: boolean, most: number): [number, number, number, number] {
        const radius = Math.min(withTotals ? RADIUS - 1 : RADIUS, most);
        const isWhole = !isStacked || withTotals;
        const start = isWhole || isFirst ? radius : 0;
        const end = isWhole || isLast ? radius : 0;
        return shape.horizontal ? [start, end, end, start] : [start, start, end, end];
    }
</script>

{#each bars as { id, ...bar } (id)}
    <Rect {...bar} />
{/each}
