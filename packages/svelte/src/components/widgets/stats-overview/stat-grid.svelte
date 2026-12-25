<script module lang="ts">
    // More characters than half a phone holds of a figure.
    const LONG = 11;
</script>

<script lang="ts">
    import type { Stat } from '@halogenhq/core';
    import { gridItem, hasLine, statPlaces } from '@halogenhq/core/grid';
    import { GridLayout } from '@/components/fields/grid';
    import type { WidgetReload } from '@/components/widgets/widget-reload';
    import { cn } from '@/lib/cn';
    import { styleOf } from '@/lib/style';
    import StatCell from './stat-cell.svelte';
    import { useWritten } from './use-written';

    let { stats, reload, isHeaded }: { stats: Stat[]; reload?: WidgetReload; isHeaded: boolean } = $props();

    const written = useWritten();
    const figures = $derived(stats.map((stat) => written(stat, stat.value) ?? stat.value));
    const places = $derived(
        statPlaces(
            stats.map((stat, index) => ({
                isWide: (!!reload && !!stat.ranges && !!stat.range) || hasLine(stat),
                hasLine: hasLine(stat),
                isLong: String(figures[index] ?? '').length > LONG,
            })),
        ),
    );
    const spans = $derived.by(() => {
        const { columns, spans } = places;
        return stats.map((_, index) => gridItem(columns, { columnSpan: spans[index] }, 1));
    });
</script>

<!-- Each figure draws the rules before and over it, which the card cuts at its own edges. -->
<GridLayout class={cn('-ms-px gap-0', !isHeaded && '-mt-px')} columns={places.columns}>
    {#each stats as stat, index (index)}
        <div class={cn('min-w-0 border-s border-t', spans[index].className)} style={styleOf(spans[index].style)}>
            <StatCell {stat} figure={figures[index]} isLineUnder={places.isLineUnder} {reload} />
        </div>
    {/each}
</GridLayout>
