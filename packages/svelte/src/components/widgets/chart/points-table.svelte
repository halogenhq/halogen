<script lang="ts">
    import type { Chart } from '@halogenhq/core';
    import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
    import { useTranslator } from '@/lib/i18n';
    import { useFormats } from './use-formats.svelte';
    import ValueLink from './value-link.svelte';

    let { data, caption }: { data: Chart; caption?: string | null } = $props();

    const t = useTranslator();
    const format = useFormats(() => data);
    const bubble = $derived(data.type === 'bubble');
    const points = $derived(
        data.datasets.flatMap(({ label, points, urls }) =>
            (points ?? []).map((point, index) => ({ label, url: urls?.[index], ...point })),
        ),
    );
</script>

<Table>
    {#if caption}
        <caption class="sr-only">
            {caption}
        </caption>
    {/if}
    <TableHeader>
        <TableRow>
            <TableHead scope="col">{t('widgets.chart.dataset')}</TableHead>
            <TableHead class="text-end" scope="col">{t('widgets.chart.x')}</TableHead>
            <TableHead class="text-end" scope="col">{t('widgets.chart.y')}</TableHead>
            {#if bubble}
                <TableHead class="text-end" scope="col">{t('widgets.chart.size')}</TableHead>
            {/if}
        </TableRow>
    </TableHeader>
    <TableBody>
        {#each points as point, index (index)}
            <TableRow>
                <TableHead class="font-normal" scope="row">{point.label}</TableHead>
                <TableCell class="text-end tabular-nums">{format.current.number(point.x)}</TableCell>
                <TableCell class="text-end tabular-nums">
                    <ValueLink url={point.url}>{format.current.value(point.y)}</ValueLink>
                </TableCell>
                {#if bubble}
                    <TableCell class="text-end tabular-nums">{format.current.number(point.r)}</TableCell>
                {/if}
            </TableRow>
        {/each}
    </TableBody>
</Table>
