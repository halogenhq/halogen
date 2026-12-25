<script module lang="ts">
    const MARGIN = 5;
    const TICKS = 5;
    const LABEL_GAP = 8;
    const COS_45 = Math.cos(Math.PI / 4);
</script>

<script lang="ts">
    import { anchorBeside, extentOf, niceTicks, onCircle, scaleOf, type Point } from '@halogenhq/core/chart-layout';
    import { radarRows, seriesKey } from '@halogenhq/core/chart-shape';
    import AxisLabel from './axis-label.svelte';
    import type { Hover, Tip } from './hover';
    import HoverLayer from './hover-layer.svelte';
    import type { SizedProps } from './props';

    // The radar's rings and spokes, without the values along them.
    let { data, name, marks, format, size }: SizedProps = $props();

    const rows = $derived(radarRows(data));
    const center = $derived({ x: size.width / 2, y: size.height / 2 });
    const plot = $derived({
        left: MARGIN,
        top: MARGIN,
        width: Math.max(0, size.width - 2 * MARGIN),
        height: Math.max(0, size.height - 2 * MARGIN),
    });
    const radius = $derived((Math.min(plot.width, plot.height) / 2) * 0.8);
    const turn = $derived((2 * Math.PI) / rows.length);
    const ticks = $derived(niceTicks(extentOf(data.datasets.flatMap(({ data }) => data ?? [])), TICKS, false));
    const reachOf = $derived(scaleOf([ticks[0], ticks[ticks.length - 1]], [0, radius]));
    const at = (row: number, reach: number) => onCircle(center, reach, row * turn);
    const joined = (points: Point[]) => points.map(({ x, y }) => `${x},${y}`).join(' ');

    const rings = $derived(ticks.map((tick) => joined(rows.map(({ row }) => at(row, reachOf(tick))))));
    const shapes = $derived(
        data.datasets.map((_, index) => {
            const points = rows.flatMap((row) => {
                const value = row[seriesKey(index)] as number | undefined;
                return value === undefined ? [] : [{ row: row.row, ...at(row.row, reachOf(value)) }];
            });
            return { points, path: joined(points), color: marks[index] };
        }),
    );
    const labels = $derived(
        data.labels.map((label, row) => {
            const place = at(row, radius + LABEL_GAP);
            const height = Math.cos(row * turn);
            const isBeside = Math.abs(Math.sin(row * turn)) > COS_45 + 1e-6;
            const side = isBeside ? 'beside' : height > 0 ? 'above' : 'under';
            return {
                ...place,
                side,
                anchor: anchorBeside(place.x, center.x),
                text: format.label(label),
            } as const;
        }),
    );

    let hover = $state.raw<Hover>();
    const hoverOf = (row: number): Hover => ({ row, ...at(row, radius / 2) });
    function locate({ x, y }: Point): Hover | undefined {
        const [dx, dy] = [x - center.x, y - center.y];
        if (Math.hypot(dx, dy) > radius) return undefined;
        const angle = (Math.atan2(dx, -dy) + 2 * Math.PI) % (2 * Math.PI);
        return { row: Math.round(angle / turn) % rows.length, x, y };
    }
    const cursor = $derived(hover && at(hover.row, radius));
    const active = $derived(
        shapes.flatMap(({ points, color }) =>
            points.filter(({ row }) => row === hover?.row).map((point) => ({ ...point, color })),
        ),
    );
    const tip = $derived.by<Tip | undefined>(() => {
        const values = hover && rows[hover.row];
        if (!values) return undefined;
        const entries = data.datasets.flatMap(({ label }, index) => {
            const value = values[seriesKey(index)];
            return value === undefined
                ? []
                : [{ key: seriesKey(index), label, value: format.value(value), color: marks[index] }];
        });
        return { title: format.longLabel(data.labels[values.row]), entries };
    });
</script>

<HoverLayer bind:hover {name} {size} {plot} {tip} {locate} rows={rows.length} {hoverOf}>
    {#each rows as { row } (`spoke-${row}`)}
        <line class="stroke-border" x1={center.x} y1={center.y} x2={at(row, radius).x} y2={at(row, radius).y} />
    {/each}
    {#each rings as ring, index (`ring-${index}`)}
        <polygon class="stroke-border" points={ring} fill="none" />
    {/each}
    {#each shapes as shape, index (`shape-${index}`)}
        <polygon points={shape.path} fill={shape.color} fill-opacity="0.2" stroke={shape.color} />
    {/each}
    {#each labels as label, row (`label-${row}`)}
        <AxisLabel category {...label} />
    {/each}
    {#if cursor}
        <line class="stroke-border" x1={center.x} y1={center.y} x2={cursor.x} y2={cursor.y} />
        {#each active as dot, index (`dot-${index}`)}
            <circle cx={dot.x} cy={dot.y} r="4" fill={dot.color} />
        {/each}
    {/if}
</HoverLayer>
