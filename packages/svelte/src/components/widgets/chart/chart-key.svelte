<script lang="ts">
    import type { Chart } from '@halogenhq/core';
    import { chartMarks, isSliced } from '@halogenhq/core/chart';
    import { useTranslator } from '@/lib/i18n';
    import { styleOf } from '@/lib/style';
    import { useFormats } from './use-formats.svelte';

    // The legend of a chart with several series, or of a pie's slices, in the order of their declaration.
    let {
        data,
        colorsGroups = false,
        heading,
    }: { data: Chart; heading?: string | null; colorsGroups?: boolean } = $props();

    const t = useTranslator();
    const format = useFormats(() => data);
    const names = $derived(
        isSliced(data) ? data.labels.map(format.current.longLabel) : data.datasets.map(({ label }) => label),
    );
    const marks = $derived(chartMarks(data, colorsGroups).marks);
</script>

{#if names.length > 1 || isSliced(data)}
    <ul
        class="flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-muted-foreground"
        aria-label={t('widgets.chart.legend', { heading: heading || t('widgets.chart.unnamed') })}
    >
        {#each names as name, index (index)}
            <li class="flex items-center gap-1.5">
                <span
                    class="size-2 rounded-[2px]"
                    aria-hidden="true"
                    style={styleOf({ background: marks[index] })}
                ></span>
                {name}
            </li>
        {/each}
    </ul>
{/if}
