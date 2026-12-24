<script module lang="ts">
    // Between the pointer and the tooltip.
    const OFFSET = 10;

    // After `at`, or before it where the tooltip would cross the plot's end.
    function placed(at: number, size: number, start: number, length: number) {
        const after = at + OFFSET;
        return Math.max(after + size > start + length ? at - size - OFFSET : after, start);
    }
</script>

<script lang="ts">
    import type { Plot, Point } from '@halogenhq/core/chart-layout';
    import { getChartContext } from 'layerchart';
    import { untrack } from 'svelte';
    import { ChartTooltipContent } from '@/components/ui/chart';
    import { styleOf } from '@/lib/style';
    import type { Tip } from './hover';

    // The registry's tooltip, which reads the figures from the chart's, with the values written in the chart's format.
    let { tip, at, plot }: { tip: Tip; at: Point; plot: Plot } = $props();

    const context = getChartContext();
    let size = $state.raw<{ width: number; height: number }>();
    const place = $derived(
        size && {
            x: placed(at.x, size.width, plot.left, plot.width),
            y: placed(at.y, size.height, plot.top, plot.height),
        },
    );

    $effect.pre(() => {
        const point = { x: at.x, y: at.y };
        const data = Object.fromEntries(tip.entries.map(({ key, value }) => [key, value]));
        untrack(() => context.tooltip.show({ point, data }));
    });

    function measure(box: HTMLElement) {
        const read = () => (size = { width: box.offsetWidth, height: box.offsetHeight });
        const observer = new ResizeObserver(read);
        observer.observe(box);
        read();
        return () => observer.disconnect();
    }
</script>

<div
    class="pointer-events-none absolute top-0 left-0 z-1 w-max"
    data-slot="chart-tooltip"
    style={styleOf({
        ...(place && { transform: `translate(${place.x}px, ${place.y}px)` }),
        visibility: place ? 'visible' : 'hidden',
    })}
    {@attach measure}
>
    <ChartTooltipContent
        hideLabel={tip.title === undefined}
        labelFormatter={() => tip.title ?? ''}
        formatter={(value) => String(value)}
    />
</div>
