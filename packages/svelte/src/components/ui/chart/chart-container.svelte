<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';
    import ChartStyle from './chart-style.svelte';
    import { setChart, type ChartConfig } from './context';

    const uid = $props.id();

    let {
        id,
        class: className,
        children,
        config,
        ...props
    }: SvelteHTMLElements['div'] & { config: ChartConfig } = $props();

    const chartId = $derived(`chart-${id ?? uid.replace(/:/g, '')}`);

    setChart({
        get config() {
            return config;
        },
    });
</script>

<!-- LayerChart's lines, ticks and points, in the registry's look. -->
<div
    data-slot="chart"
    data-chart={chartId}
    class={cn(
        'flex aspect-video justify-center overflow-visible text-xs',
        '[&_.lc-highlight-point]:stroke-transparent',
        '[&_.lc-line]:stroke-border/50',
        '[&_.lc-highlight-line]:stroke-0',
        '[&_.lc-area-path]:opacity-100 [&_.lc-highlight-line]:opacity-100 [&_.lc-highlight-point]:opacity-100 [&_.lc-spline-path]:opacity-100 [&_.lc-text]:text-xs [&_.lc-text-svg]:overflow-visible',
        '[&_.lc-axis-tick]:stroke-0',
        '[&_.lc-rule-x-line:not(.lc-grid-x-rule)]:stroke-0 [&_.lc-rule-y-line:not(.lc-grid-y-rule)]:stroke-0',
        '[&_.lc-grid-x-radial-circle]:stroke-border [&_.lc-grid-x-radial-line]:stroke-border',
        '[&_.lc-grid-y-radial-circle]:stroke-border [&_.lc-grid-y-radial-line]:stroke-border',
        '[&_.lc-legend-swatch-button]:items-center [&_.lc-legend-swatch-button]:gap-1.5',
        '[&_.lc-legend-swatch-group]:items-center [&_.lc-legend-swatch-group]:gap-4',
        '[&_.lc-legend-swatch]:size-2.5 [&_.lc-legend-swatch]:rounded-[2px]',
        '[&_.lc-labels-text:not([fill])]:fill-foreground [&_text]:stroke-transparent',
        '[&_.lc-axis-tick-label]:fill-muted-foreground [&_.lc-axis-tick-label]:font-normal',
        '[&_.lc-tooltip-rects-g]:fill-transparent',
        '[&_.lc-layout-svg-g]:fill-transparent',
        '[&_.lc-root-container]:w-full',
        className,
    )}
    {...props}
>
    <ChartStyle id={chartId} {config} />
    {@render children?.()}
</div>
