<script lang="ts">
    import type { Plot, Point, Size } from '@halogenhq/core/chart-layout';
    import { markClicks } from '@halogenhq/core/chart-shape';
    import { Chart, Svg } from 'layerchart/svg';
    import type { Snippet } from 'svelte';
    import ChartTip from './chart-tip.svelte';
    import type { Hover, Tip } from './hover';

    // The drawing with its tooltip. The arrow keys step through a chart's categories, `rows` of them. A chart without them
    // is a picture, whose values the table lists.
    let {
        rows,
        rtl,
        locate,
        hoverOf,
        name,
        size,
        plot,
        tip,
        hover = $bindable(),
        children,
    }: {
        name: string;
        size: Size;
        // The tooltip stays within it.
        plot: Plot;
        tip: Tip | undefined;
        // What lies under the pointer.
        locate: (point: Point) => Hover | undefined;
        rows?: number;
        rtl?: boolean;
        hoverOf?: (row: number) => Hover;
        hover: Hover | undefined;
        children: Snippet;
    } = $props();

    // A series' own `value` would name the field that holds it.
    const series = $derived(tip?.entries.map(({ key, label, color }) => ({ key, label, color })));

    // The category that the keyboard was last on.
    let stepped = 0;

    function under(event: { clientX: number; clientY: number }, element: EventTarget | null) {
        const { left, top } = (element as HTMLElement).getBoundingClientRect();
        return locate({ x: event.clientX - left, y: event.clientY - top });
    }

    const clicks = markClicks();
    function open(event: MouseEvent) {
        const mark = under(event, event.currentTarget);
        if (mark?.url) clicks.open(mark.url, mark.row, event);
    }

    function step(to: number) {
        if (!rows || !hoverOf) return;
        stepped = Math.min(Math.max(to, 0), rows - 1);
        hover = hoverOf(stepped);
    }

    function press({ key }: KeyboardEvent) {
        const row = hover?.row ?? stepped;
        const forward = rtl ? 'ArrowLeft' : 'ArrowRight';
        if (key === 'ArrowLeft' || key === 'ArrowRight') step(row + (key === forward ? 1 : -1));
        else if (key === 'Enter' && hover) hover = undefined;
        else if (key === 'Enter') step(row);
    }
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div
    class={['absolute inset-0 outline-none', hover?.url && 'cursor-pointer']}
    role={rows === undefined ? 'img' : 'application'}
    aria-label={name}
    tabindex={rows === undefined ? undefined : 0}
    onpointerdown={(event) => clicks.press(event.pointerType)}
    onclick={open}
    onmousemove={(event) => (hover = under(event, event.currentTarget))}
    onmouseleave={() => (hover = undefined)}
    ontouchmove={(event) => (hover = under(event.touches[0], event.currentTarget))}
    onfocus={() => !hover && step(0)}
    onblur={() => (hover = undefined)}
    onkeydown={press}
>
    <!-- The marks are given in the drawing's own pixels, which the axes lay out. -->
    <Chart
        {...size}
        data={[]}
        x="x"
        y="y"
        xDomain={[0, size.width]}
        yDomain={[0, size.height]}
        yRange={[0, size.height]}
        {series}
        tooltipContext={{ mode: 'manual' }}
    >
        <Svg direction="ltr" aria-hidden="true">{@render children()}</Svg>
        {#if hover && tip && tip.entries.length > 0}
            <ChartTip {tip} at={hover} {plot} />
        {/if}
    </Chart>
</div>
