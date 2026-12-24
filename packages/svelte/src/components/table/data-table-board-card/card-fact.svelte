<script lang="ts">
    import { cellState, type Column, type ResourceRecord } from '@halogenhq/core';
    import { isBlank } from '@/components/columns/placeholder';
    import { Tip } from '@/components/patterns/tip';
    import { CardCell, WITHOUT_TEXT } from '@/components/table/data-table-cards';
    import { cn } from '@/lib/cn';
    import CardDay from './card-day.svelte';
    import { isPlainDate, tipOf } from './facts';

    let { column, record, labelled }: { column: Column; record: ResourceRecord; labelled: boolean } = $props();
    const own = $derived(cellState(record, column.name));
    const value = $derived(record[column.name]);
    const day = $derived(
        !isBlank(value) && isPlainDate(column) && !own?.url && typeof value === 'string'
            ? { column, value }
            : undefined,
    );
    const tip = $derived(labelled || day || own?.peek || own?.tooltip ? undefined : tipOf(column, value));
</script>

<!-- A day of the panel's own format is short, so the days of a column line up at its end, where one moves for the
         checkbox. -->
<div
    class={cn(
        'flex max-w-full min-w-0 gap-1',
        day &&
            !labelled &&
            'ms-auto text-muted-foreground transition-transform duration-100 pointer-fine:group-focus-within/card:-translate-x-6 pointer-fine:group-hover/card:-translate-x-6 pointer-fine:group-data-selecting/board:-translate-x-6 pointer-fine:group-focus-within/card:rtl:translate-x-6 pointer-fine:group-hover/card:rtl:translate-x-6 pointer-fine:group-data-selecting/board:rtl:translate-x-6',
        WITHOUT_TEXT.has(column.component) ? 'items-center' : 'items-baseline',
    )}
>
    <dt class={labelled ? 'shrink-0 text-muted-foreground' : 'sr-only'}>{column.label}</dt>
    <dd class="flex min-w-0" data-column={column.name}>
        {#if day}
            <CardDay {...day} {labelled} />
        {:else if tip}
            <Tip type="label" text={tip}>
                {#snippet render({ props })}
                    <span class="flex min-w-0" {...props}><CardCell {column} {record} truncate /></span>
                {/snippet}
            </Tip>
        {:else}
            <CardCell {column} {record} truncate />
        {/if}
    </dd>
</div>
