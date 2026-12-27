<script lang="ts">
    import type { Chart } from '@halogenhq/core';
    import { isChartEmpty } from '@halogenhq/core/chart';
    import type { Snippet } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';
    import ChartKey from './chart-key.svelte';

    // What a chart's card shows beside its title: its legend, which leaves the drawing its height, then the toggle of its
    // values and the controls of a chart that has some.
    let {
        data,
        shown = true,
        colorsGroups = false,
        heading,
        withData = $bindable(),
        controls,
    }: {
        data: Chart;
        heading?: string | null;
        shown?: boolean;
        colorsGroups?: boolean;
        withData: boolean;
        controls?: Snippet;
    } = $props();

    const t = useTranslator();
    const draws = $derived(shown && !isChartEmpty(data));
</script>

{#if draws}
    <div class="order-last basis-full empty:hidden @lg:order-none @lg:min-w-48 @lg:flex-1">
        <ChartKey {data} {heading} {colorsGroups} />
    </div>
{/if}
<div class="ms-auto flex shrink-0 items-center gap-1 empty:hidden">
    {#if draws}
        <Button
            class="last:-me-2.75"
            variant="ghost"
            size="sm"
            aria-expanded={withData}
            onclick={() => (withData = !withData)}
        >
            {t(withData ? 'widgets.chart.hide_data' : 'widgets.chart.data')}
        </Button>
    {/if}
    {@render controls?.()}
</div>
