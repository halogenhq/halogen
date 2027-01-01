<script lang="ts">
    import type { Column } from '@halogenhq/core';
    import { cardImage, cardPlaces, factKind, hasSwatch, type RowState } from '@halogenhq/core/table';
    import CardMenuTrigger from '@/components/table/data-table-board-menu/card-menu-trigger.svelte';
    import type { CardMenuController } from '@/components/table/data-table-board-menu/controller';
    import BoardHandle from '@/components/table/data-table-board/board-handle.svelte';
    import { CardBox, CardCell, CardImage, DescriptionCell } from '@/components/table/data-table-cards';
    import {
        ExpandCell,
        RowExpansionPanel,
        RowHooks,
        SelectRowCheckbox,
        useRows,
    } from '@/components/table/data-table-cells';
    import { cn } from '@/lib/cn';
    import CardFact from './card-fact.svelte';

    // The corner at the end of the facts' line, whose room the line keeps. A mouse finds the checkbox there and drags the
    // whole card, the keyboard finds the handle, and a finger has the handle until it selects cards.
    const CHECKBOX =
        'absolute end-2.5 bottom-3 flex transition-opacity duration-100 pointer-coarse:hidden pointer-coarse:group-data-selecting/board:flex pointer-fine:opacity-0 pointer-fine:group-hover/card:opacity-100 pointer-fine:focus-within:opacity-100 pointer-fine:group-data-selecting/board:opacity-100';

    const HANDLE =
        'absolute end-1.5 bottom-2 z-1 flex rounded-md bg-card-raised empty:hidden pointer-coarse:group-data-selecting/board:hidden pointer-fine:not-focus-within:pointer-events-none pointer-fine:not-focus-within:opacity-0';

    // A card as narrow as a board's column: its title with the menu at the end of the first line, then one line for each of
    // the description and the facts, 24 px apart.
    let {
        state: row,
        columns,
        linkColumn,
        isFixed,
        factsId,
        label,
        controller,
        isMovable,
        instructions,
    }: {
        state: RowState;
        // Of what describes the card, which a screen reader reads after its name.
        factsId: string;
        label: string;
        columns: Column[];
        // Titles a card whose columns name no title.
        linkColumn: string | undefined;
        controller: CardMenuController;
        isMovable: boolean;
        // It keeps to its column.
        isFixed: boolean;
        instructions: string;
    } = $props();
    const rows = useRows();
    const record = $derived(row.record);
    // Over the card's own surface.
    const tint = $derived(rows.tint(row.record, 0, 'pinned'));
    const places = $derived(cardPlaces(columns, linkColumn, rows.linkColumns, record));
    // As on the cards of a phone, a swatch leads the line under the title.
    const lead = $derived(
        places.under || places.description ? places.meta.find((column) => hasSwatch(column, record)) : undefined,
    );
    const image = $derived(cardImage(columns, linkColumn));
    const facts = $derived.by(() => {
        const { badge, meta } = places;
        const kinds = columns
            .filter((column) => (column.card === 'meta' || meta.includes(column)) && column !== lead)
            .map((column) => factKind(column, record));
        const isLabelled = (column: Column) => {
            const kind = factKind(column, record);
            return (
                kind === null ||
                typeof record[column.name] === 'boolean' ||
                kinds.filter((other) => other === kind).length > 1
            );
        };
        return [
            ...(badge ? [{ column: badge, labelled: false }] : []),
            ...meta.filter((column) => column !== lead).map((column) => ({ column, labelled: isLabelled(column) })),
        ];
    });
    const hasActions = $derived(Object.keys(row.actions).length > 0);
</script>

<CardBox
    class={cn(
        'flex-col flex-nowrap items-stretch gap-1 border-transparent bg-card-raised shadow-xs contrast-more:border-border',
        tint,
    )}
    state={row}
    isCell
>
    <div class="flex min-w-0 items-start gap-2">
        {#if image}
            <CardImage column={image} value={record[image.name]} />
        {/if}
        <!-- Over the target of the control under it, and 24 px high where the title takes one line. -->
        {#if places.title}
            <div
                class="relative z-1 flex min-w-0 flex-1 font-semibold wrap-break-word [&_*]:max-w-full [&_*]:min-w-0 [&_a]:-my-0.5 [&_a]:py-0.5"
                data-column={places.title.name}
            >
                <CardCell column={places.title} {record} withoutDescription />
            </div>
        {/if}
        <div class="-my-0.5 ms-auto -me-1.5 flex shrink-0">
            {#if hasActions || row.canSelect || !isFixed}
                <CardMenuTrigger state={row} {controller} selectsOnly={!hasActions && isFixed} />
            {/if}
        </div>
    </div>
    <div class="contents" id={factsId}>
        {#if places.under || places.description}
            <div class="flex min-w-0 items-center gap-2 text-[0.8125rem]/5 text-muted-foreground">
                <!-- Its control's target reaches past the line, which stays as high as its text. -->
                {#if lead}
                    <div
                        class="-my-3 flex max-w-1/2 min-w-0 shrink-0 text-foreground has-[button]:-me-2"
                        data-column={lead.name}
                    >
                        <span class="sr-only">{`${lead.label}: `}</span>
                        <CardCell column={lead} {record} truncate />
                    </div>
                {/if}
                {#if places.under}
                    <span class="truncate" data-column={places.title!.name} data-cell-description="">
                        {places.under}
                    </span>
                {:else if places.description}
                    <DescriptionCell column={places.description} {record} />
                {/if}
            </div>
        {/if}
        {#if places.description && places.under}
            <div class="flex min-w-0 text-muted-foreground">
                <DescriptionCell column={places.description} {record} />
            </div>
        {/if}
        <div class="mt-0.5 flex min-h-6 min-w-0 pointer-coarse:pe-6">
            {#if facts.length > 0}
                <dl
                    class="flex min-w-0 flex-1 flex-wrap items-baseline gap-x-3 gap-y-1 text-[0.8125rem]/5 [&_a]:-my-1 [&_a]:min-h-6"
                >
                    {#each facts as { column, labelled } (column.name)}
                        <CardFact {column} {record} {labelled} />
                    {/each}
                </dl>
            {/if}
        </div>
    </div>
    {#if row.expands || rows.hasHooks}
        <div class="flex items-center justify-end gap-1">
            <RowHooks />
            <ExpandCell inline />
        </div>
    {/if}
    <RowExpansionPanel />
    <div class={CHECKBOX}><SelectRowCheckbox /></div>
    <div class={cn(HANDLE, tint)}>
        {#if isMovable}
            <BoardHandle value={row.key} {label} {instructions} />
        {/if}
    </div>
</CardBox>
