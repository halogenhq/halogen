<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';
    import { chunks } from '@/lib/page-chunks';

    // It measures its card, so the server's page holds its place and its table.
    const ChartDrawing = lazyPart(chunks.chartDrawing, 'ChartDrawing');
</script>

<script lang="ts">
    import type { Chart } from '@halogenhq/core';
    import { chartHeight, chartMarks, isPartialBucket, saysTotals, type ChartSize } from '@halogenhq/core/chart';
    import BrowserSuspense from '@/components/browser-suspense.svelte';
    import { Skeleton } from '@/components/ui/skeleton';
    import { useTranslator } from '@/lib/i18n';
    import { styleOf } from '@/lib/style';
    import { useFormats } from './use-formats.svelte';

    let {
        data,
        colorsGroups,
        heading,
        size,
    }: { data: Chart; heading?: string | null; size: ChartSize; colorsGroups: boolean } = $props();

    const t = useTranslator();
    const format = useFormats(() => data);
    const drawn = $derived(chartMarks(data, colorsGroups));
    const partial = (row: number) => isPartialBucket(data, row);
</script>

<div style={styleOf({ 'block-size': `${chartHeight(data, size)}px` })}>
    <BrowserSuspense>
        <ChartDrawing
            {data}
            name={heading || t('widgets.chart.unnamed')}
            groups={drawn.groups}
            marks={drawn.marks}
            format={format.current}
            {partial}
            withTotals={size === 'band' && saysTotals(data)}
        />
        {#snippet fallback()}
            <Skeleton class="size-full" />
        {/snippet}
    </BrowserSuspense>
</div>
