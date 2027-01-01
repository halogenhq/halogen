<script module lang="ts">
    // Room for a line of text around the slices, 20 px out, where their values stand.
    const MARGIN = 28;
    const LABEL_OFFSET = 20;
    // A thinner slice's value would run into the next one's, and the table and the tooltip have it.
    const THINNEST = 0.04;
</script>

<script lang="ts">
    import { anchorBeside, onCircle, type Point } from '@halogenhq/core/chart-layout';
    import { chartSlices, markUrl } from '@halogenhq/core/chart-shape';
    import { Arc, Group } from 'layerchart/svg';
    import type { Hover, Tip } from './hover';
    import HoverLayer from './hover-layer.svelte';
    import type { SizedProps } from './props';

    let { data, name, marks, format, size }: SizedProps = $props();

    const slices = $derived(chartSlices(data, marks));
    const plot = $derived({
        left: MARGIN,
        top: MARGIN,
        width: Math.max(0, size.width - 2 * MARGIN),
        height: Math.max(0, size.height - 2 * MARGIN),
    });
    const center = $derived({ x: size.width / 2, y: size.height / 2 });
    const radius = $derived(Math.min(plot.width, plot.height) / 2);
    const hole = $derived(data.type === 'doughnut' ? radius * 0.6 : 0);

    const arcs = $derived.by(() => {
        const total = slices.reduce((sum, slice) => sum + slice.size, 0);
        let from = 0;
        return slices.map((slice) => {
            const share = total > 0 ? slice.size / total : 0;
            const start = from;
            from += share * 2 * Math.PI;
            return { slice, share, start, end: from, reach: slice.reach * radius };
        });
    });
    const values = $derived(
        arcs
            .filter(({ share }) => share >= THINNEST)
            .map(({ slice, start, end, reach }) => {
                const place = onCircle(center, reach + LABEL_OFFSET, (start + end) / 2);
                return {
                    ...place,
                    row: slice.row,
                    anchor: anchorBeside(place.x, center.x),
                    text: format.value(slice.figure),
                };
            }),
    );

    let hover = $state.raw<Hover>();
    function locate({ x, y }: Point): Hover | undefined {
        const [dx, dy] = [x - center.x, y - center.y];
        const far = Math.hypot(dx, dy);
        const angle = (Math.atan2(dx, -dy) + 2 * Math.PI) % (2 * Math.PI);
        const arc = arcs.find(({ start, end, reach }) => angle >= start && angle < end && far >= hole && far <= reach);
        if (!arc) return undefined;
        const middle = onCircle(center, (hole + arc.reach) / 2, (arc.start + arc.end) / 2);
        return { ...middle, row: arc.slice.row, url: markUrl(data, 0, arc.slice.row) };
    }
    const tip = $derived.by<Tip | undefined>(() => {
        const slice = hover && slices[hover.row];
        if (!slice) return undefined;
        const { row, figure, fill } = slice;
        const label = format.longLabel(data.labels[row]);
        return { entries: [{ key: slice.slice, label, value: format.value(figure), color: fill }] };
    });
</script>

<HoverLayer bind:hover {name} {size} {plot} {tip} {locate}>
    <Group {...center}>
        {#each arcs as { slice, start, end, reach } (slice.slice)}
            <Arc
                startAngle={start}
                endAngle={end}
                innerRadius={hole}
                outerRadius={reach}
                cornerRadius={0}
                padAngle={0}
                fill={slice.fill}
                stroke="var(--card)"
                strokeWidth={2}
            />
        {/each}
    </Group>
    {#each values as value (value.row)}
        <text
            class="fill-foreground text-xs font-medium"
            x={value.x}
            y={value.y}
            text-anchor={value.anchor}
            dominant-baseline="central"
        >
            {value.text}
        </text>
    {/each}
</HoverLayer>
