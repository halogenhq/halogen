<script module lang="ts">
    // The area of a point, and of the smallest and the largest bubble, in square pixels.
    const POINT = 64;
    const BUBBLES: [number, number] = [40, 640];
    const TICKS = 5;
</script>

<script lang="ts">
    import {
        AXIS,
        LINE,
        TICK_GAP,
        extentOf,
        niceTicks,
        scaleOf,
        shownTicks,
        type Point,
    } from '@halogenhq/core/chart-layout';
    import { Circle } from 'layerchart/svg';
    import { useDirection, useTranslator } from '@/lib/i18n';
    import AxisLabel from './axis-label.svelte';
    import type { Hover, Tip } from './hover';
    import HoverLayer from './hover-layer.svelte';
    import type { SizedProps } from './props';

    // A scatter's and a bubble's points, a bubble's area as large as its size.
    let { data, name, marks, format, size, measure }: SizedProps = $props();

    const t = useTranslator();
    const direction = useDirection();
    const rtl = $derived(direction.current === 'rtl');
    const bubble = $derived(data.type === 'bubble');

    const points = $derived.by(() => {
        const given = data.datasets.flatMap(({ points }, dataset) =>
            (points ?? []).map((point) => ({ ...point, dataset })),
        );
        const largest = Math.max(0, ...given.map(({ r }) => r ?? 0));
        return given.map((point) => {
            const share = largest > 0 ? (point.r ?? 0) / largest : 0.5;
            const area = bubble ? BUBBLES[0] + share * (BUBBLES[1] - BUBBLES[0]) : POINT;
            return { ...point, radius: Math.sqrt(area / Math.PI) };
        });
    });

    const layout = $derived.by(() => {
        const across = niceTicks(extentOf(points.map(({ x }) => x)), TICKS, false);
        const up = niceTicks(extentOf(points.map(({ y }) => y)), TICKS, false);
        const beside = up.map((value) => ({ value, text: format.value(value) }));
        const side = Math.round(Math.max(...beside.map(({ text }) => measure(text)))) + TICK_GAP;
        const plot = {
            left: rtl ? 12 : side,
            top: 12,
            width: Math.max(0, size.width - side - 12),
            height: Math.max(0, size.height - 12 - AXIS),
        };
        const [left, right, top, bottom] = [plot.left, plot.left + plot.width, plot.top, plot.top + plot.height];
        const domain = (ticks: number[]): [number, number] => [ticks[0], ticks[ticks.length - 1]];
        const xAt = scaleOf(domain(across), rtl ? [right, left] : [left, right]);
        const yAt = scaleOf(domain(up), [bottom, top]);
        return {
            plot,
            right,
            bottom,
            xAt,
            yAt,
            columns: across.map(xAt),
            rows: up.map(yAt),
            beside: shownTicks(
                beside.map((tick) => ({ ...tick, at: yAt(tick.value) })),
                { length: size.height, gap: 5, sizeOf: () => LINE },
            ),
            under: shownTicks(
                across.map((value) => ({ value, text: format.number(value), at: xAt(value) })),
                { length: size.width, gap: 5, sizeOf: ({ text }) => measure(text) },
            ),
        };
    });
    const axis = $derived(
        rtl
            ? ({ x: layout.right + TICK_GAP, anchor: 'start' } as const)
            : ({ x: layout.plot.left - TICK_GAP, anchor: 'end' } as const),
    );

    let hover = $state.raw<Hover>();
    function locate({ x, y }: Point): Hover | undefined {
        // The last one drawn lies over the others.
        for (const [row, point] of [...points.entries()].reverse()) {
            const place = { x: layout.xAt(point.x), y: layout.yAt(point.y) };
            if (Math.hypot(place.x - x, place.y - y) <= point.radius) return { ...place, row };
        }
        return undefined;
    }
    const tip = $derived.by<Tip | undefined>(() => {
        const point = hover && points[hover.row];
        if (!point) return undefined;
        const color = marks[point.dataset];
        const entries = [
            { key: 'x', label: t('widgets.chart.x'), value: format.number(point.x), color },
            { key: 'y', label: t('widgets.chart.y'), value: format.value(point.y), color },
        ];
        if (bubble && point.r != null) {
            entries.push({
                key: 'r',
                label: t('widgets.chart.size'),
                value: format.number(point.r),
                color,
            });
        }
        return { title: data.datasets[point.dataset].label, entries };
    });
</script>

<HoverLayer bind:hover {name} {size} plot={layout.plot} {tip} {locate}>
    {#each layout.columns as column (`column-${column}`)}
        <line class="stroke-border/50" x1={column} x2={column} y1={layout.plot.top} y2={layout.bottom} />
    {/each}
    {#each layout.rows as row (`row-${row}`)}
        <line class="stroke-border/50" x1={layout.plot.left} x2={layout.right} y1={row} y2={row} />
    {/each}
    {#each layout.under as tick (`under-${tick.value}`)}
        <AxisLabel x={tick.at} y={layout.bottom + TICK_GAP} text={tick.text} anchor="middle" side="under" />
    {/each}
    {#each layout.beside as tick (`beside-${tick.value}`)}
        <AxisLabel x={axis.x} y={tick.at} text={tick.text} anchor={axis.anchor} />
    {/each}
    {#each points as point, index (index)}
        <Circle cx={layout.xAt(point.x)} cy={layout.yAt(point.y)} r={point.radius} fill={marks[point.dataset]} />
    {/each}
    {#if hover}
        <line class="stroke-border" x1={hover.x} x2={hover.x} y1={layout.plot.top} y2={layout.bottom} />
        <line class="stroke-border" x1={layout.plot.left} x2={layout.right} y1={hover.y} y2={hover.y} />
    {/if}
</HoverLayer>
