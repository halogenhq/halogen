<script lang="ts">
    import type { Alignment, Column, ColumnLayout, ContainerSize, ResourceRecord } from '@halogenhq/core';
    import { cn } from '@/lib/cn';
    import CardCell from './card-cell.svelte';
    import CardPanel from './card-panel.svelte';
    import CardPart from './card-part.svelte';

    const SPLIT_FROM: Record<ContainerSize, string> = {
        xs: 'flex-col @xs:flex-row @xs:items-center',
        sm: 'flex-col @sm:flex-row @sm:items-center',
        md: 'flex-col @md:flex-row @md:items-center',
        lg: 'flex-col @lg:flex-row @lg:items-center',
        xl: 'flex-col @xl:flex-row @xl:items-center',
        '2xl': 'flex-col @2xl:flex-row @2xl:items-center',
        '3xl': 'flex-col @3xl:flex-row @3xl:items-center',
        '4xl': 'flex-col @4xl:flex-row @4xl:items-center',
        '5xl': 'flex-col @5xl:flex-row @5xl:items-center',
        '6xl': 'flex-col @6xl:flex-row @6xl:items-center',
        '7xl': 'flex-col @7xl:flex-row @7xl:items-center',
    };

    const STACK_ALIGNMENTS: Record<Alignment, string> = {
        start: 'items-start text-start',
        center: 'items-center text-center',
        end: 'items-end text-end',
    };

    let { part, columns, record }: { part: ColumnLayout; columns: Map<string, Column>; record: ResourceRecord } =
        $props();
    const column = $derived(part.type === 'column' ? columns.get(part.name) : undefined);
    const layout = $derived.by(() => {
        if (part.type === 'split') return cn('flex gap-3', part.from ? SPLIT_FROM[part.from] : 'flex-row items-center');
        if (part.type === 'stack') return cn('flex flex-col gap-1', STACK_ALIGNMENTS[part.alignment ?? 'start']);
        return undefined;
    });
    // In a split, a column that grows, a stack or a panel takes the room that the other parts leave.
    const share = (inner: ColumnLayout) =>
        part.type !== 'split'
            ? undefined
            : inner.type !== 'column' || columns.get(inner.name)?.grow
              ? 'flex-1'
              : 'shrink-0';
</script>

{#if column}
    <div class="min-w-0" data-column={column.name}>
        <span class="sr-only">{`${column.label}: `}</span>
        <CardCell {column} {record} />
    </div>
{:else if part.type !== 'column'}
    {#if part.type === 'panel'}
        <CardPanel collapsible={part.collapsible === true} collapsed={part.collapsed === true}>
            {#each part.components as inner, index (index)}
                <div class={cn('min-w-0', share(inner))}><CardPart part={inner} {columns} {record} /></div>
            {/each}
        </CardPanel>
    {:else}
        <div class={layout}>
            {#each part.components as inner, index (index)}
                <div class={cn('min-w-0', share(inner))}><CardPart part={inner} {columns} {record} /></div>
            {/each}
        </div>
    {/if}
{/if}
