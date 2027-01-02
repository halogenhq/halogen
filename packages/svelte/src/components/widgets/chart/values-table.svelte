<script lang="ts">
    import type { Chart } from '@halogenhq/core';
    import { isPartialBucket, isSliced } from '@halogenhq/core/chart';
    import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
    import { useTranslator } from '@/lib/i18n';
    import { useFormats } from './use-formats.svelte';
    import ValueLink from './value-link.svelte';

    // The bucket still in progress is said so. A pie, a doughnut and a polar area show their first dataset alone.
    let { data, caption }: { data: Chart; caption?: string | null } = $props();

    const t = useTranslator();
    const format = useFormats(() => data);
    const datasets = $derived(isSliced(data) ? data.datasets.slice(0, 1) : data.datasets);

    function bucket(label: Chart['labels'][number], row: number) {
        const long = format.current.longLabel(label);
        return isPartialBucket(data, row) ? t('widgets.chart.partial', { label: long }) : long;
    }
</script>

<Table>
    {#if caption}
        <caption class="sr-only">
            {caption}
        </caption>
    {/if}
    <TableHeader>
        <TableRow>
            <TableHead scope="col">{t('widgets.chart.label')}</TableHead>
            {#each datasets as dataset, index (index)}
                <TableHead class="text-end" scope="col">{dataset.label}</TableHead>
            {/each}
        </TableRow>
    </TableHeader>
    <TableBody>
        {#each data.labels as label, row (row)}
            <TableRow>
                <TableHead class="font-normal" scope="row">{bucket(label, row)}</TableHead>
                {#each datasets as dataset, index (index)}
                    <TableCell class="text-end tabular-nums">
                        <ValueLink url={dataset.urls?.[row]}>{format.current.value(dataset.data?.[row])}</ValueLink>
                    </TableCell>
                {/each}
            </TableRow>
        {/each}
    </TableBody>
</Table>
