<script lang="ts">
    import type { Column, ColumnSummaries } from '@halogenhq/core';
    import { Skeleton } from '@/components/ui/skeleton';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { useSummaryTexts } from './summaries';
    import SummaryValue from './summary-value.svelte';

    // No header names a value's column here, so a summary that its kind's word heads takes its column's label too.
    let {
        columns,
        values,
        class: className,
    }: { columns: Column[]; values: ColumnSummaries | undefined; class?: string } = $props();
    const t = useTranslator();
    const textsOf = useSummaryTexts();
    const items = $derived(
        columns.flatMap((column) =>
            textsOf(column, values).map((text) => ({
                column,
                text,
                term: text.named
                    ? text.label
                    : t('table.summary.column', { column: column.label, summary: text.label }),
            })),
        ),
    );
</script>

<dl class={cn('ms-auto flex min-w-0 flex-wrap items-baseline justify-end gap-x-3 gap-y-0.5', className)}>
    {#each items as { column, text, term } (`${column.name}.${text.key}`)}
        <div class="flex min-w-0 items-baseline gap-1">
            <dt class="shrink-0 text-muted-foreground">{term}</dt>
            <dd class={cn('font-medium tabular-nums', !values && 'flex')} data-column={column.name}>
                {#if values}
                    <SummaryValue {column} {text} />
                {:else}
                    <Skeleton class="h-4 w-16" aria-hidden="true" />
                {/if}
            </dd>
        </div>
    {/each}
</dl>
