<script lang="ts">
    import type { Column, ColumnLayout } from '@halogenhq/core';
    import { cardImage, firstColumn, isControlColumn } from '@halogenhq/core/table';
    import {
        ActionsCell,
        ExpandCell,
        RowExpansionPanel,
        SelectRowCheckbox,
        useRows,
        type RowState,
    } from '@/components/table/data-table-cells';
    import { ItemContent, ItemMedia } from '@/components/ui/item';
    import { cn } from '@/lib/cn';
    import CardBox from './card-box.svelte';
    import CardImage from './card-image.svelte';
    import CardPart from './card-part.svelte';
    import CardPlaces from './card-places.svelte';

    const LINE =
        'rounded-none border-x-0 border-t-0 px-4 py-3 last:border-b-0 data-[state=selected]:border-border data-[state=selected]:bg-muted focus-visible:ring-inset';

    let {
        state: row,
        columns,
        layout,
        linkColumn,
        selectable,
        isLine,
        isBrief,
    }: {
        state: RowState;
        columns: Column[];
        layout: ColumnLayout[] | undefined;
        linkColumn: string | undefined;
        selectable: boolean;
        isLine: boolean;
        isBrief?: boolean;
    } = $props();
    const rows = useRows();
    const byName = $derived(new Map(columns.map((column) => [column.name, column])));
    const laidOut = $derived(layout?.length ? layout : undefined);
    const image = $derived(laidOut ? undefined : cardImage(columns, linkColumn));
    // On the middle of a control that starts the card, which is higher than a line of text.
    const startsWithControl = $derived.by(() => {
        const first = laidOut ? undefined : firstColumn(columns, linkColumn, rows.linkColumns, row.record);
        return !!first && isControlColumn(first) && !!rows.edit(row, first.name);
    });
</script>

<CardBox class={cn(isLine && LINE)} state={row}>
    <!-- As a row keeps its checkbox's cell, so that the card's image and lines start where the others' do. -->
    {#if row.canSelect || selectable}
        <ItemMedia class={cn('self-start pt-0.5', startsWithControl && 'pt-1.5 pointer-coarse:pt-3.5')}>
            {#if row.canSelect}
                <SelectRowCheckbox />
            {:else}
                <span class="size-4 shrink-0" aria-hidden="true"></span>
            {/if}
        </ItemMedia>
    {/if}
    {#if image}
        <ItemMedia><CardImage column={image} value={row.record[image.name]} /></ItemMedia>
    {/if}
    <!-- Blocks around a float rather than flex columns, which would keep the lines under the first one beside the
             actions too. A finger's targets reach past the buttons, so there the second line stays beside them. -->
    <ItemContent class="block min-w-0">
        <!-- A space inside would keep `empty:` from matching. -->
        <div
            class={cn(
                'float-end ms-2 -me-1.5 -mt-1 -mb-1.5 flex items-center gap-1 empty:hidden pointer-coarse:mb-1 pointer-coarse:gap-2.5',
                startsWithControl && 'mt-0 pointer-coarse:mt-2',
            )}
        >
            {#if rows.expands}<ExpandCell inline />{/if}<ActionsCell place={laidOut ? 'inline' : 'menu'} />
        </div>
        {#if laidOut}
            {#each laidOut as part, index (index)}
                <div class={cn(index > 0 && 'mt-1')}><CardPart {part} columns={byName} record={row.record} /></div>
            {/each}
        {:else}
            <CardPlaces {columns} {linkColumn} state={row} {isBrief} />
        {/if}
        <RowExpansionPanel />
    </ItemContent>
</CardBox>
