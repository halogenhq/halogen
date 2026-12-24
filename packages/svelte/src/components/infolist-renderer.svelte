<script lang="ts">
    import type { EntryAction, EntryStates, Infolist } from '@halogenhq/core';
    import { gridColumns } from '@halogenhq/core/grid';
    import { mainColumn, pageCards } from '@halogenhq/core/page-cards';
    import type { Snippet } from 'svelte';
    import { GridLayout } from '@/components/fields/grid';
    import type { InfolistContext } from '@/components/infolist/context';
    import InfolistItems from '@/components/infolist/infolist-items.svelte';
    import { SectionBody, SectionCard } from '@/components/patterns/section';

    // A lazy section asks for its entries' states as the prop `lazyEntries.<key>` once it scrolls into view.
    let {
        infolist,
        record,
        entryUrls,
        lazyEntries = {},
        suffixAction,
        headerAction,
        fillsPage = false,
        after,
    }: {
        infolist: Infolist;
        // With the states of the entries outside lazy sections.
        record: Readonly<Record<string, unknown>>;
        // By the entry's name.
        entryUrls: Record<string, string>;
        // The states of each lazy section that has loaded, by the section's key.
        lazyEntries?: Record<string, EntryStates>;
        // Only a record's View page runs an entry's suffix action.
        suffixAction?: Snippet<[EntryAction]>;
        // Only a record's View page runs a section's record actions.
        headerAction?: Snippet<[EntryAction]>;
        // A page's infolist shows its entries in cards: its sections are cards, and the entries between them sit in a
        // card of their own.
        fillsPage?: boolean;
        // What the record's page shows after the infolist, at the end of its main column when it has a side column.
        after?: Snippet;
    } = $props();

    const columns = $derived(gridColumns(infolist.columns));
    const context = $derived<InfolistContext>({
        values: record,
        urls: entryUrls,
        lazyEntries,
        columns,
        suffixAction,
        headerAction,
    });
    // The page's cards (core's `pageCards`): each run of entries between the sections sits in a card of its own.
    const cards = $derived(pageCards(infolist.components, 'view'));
    const inColumn = $derived(
        !!after && cards.every((card) => card.framed) && !!mainColumn(infolist.components, 'view'),
    );
</script>

<GridLayout {columns}>
    {#if fillsPage}
        {#each cards as card, index (index)}
            {#if card.framed}
                <InfolistItems
                    components={card.components}
                    {columns}
                    fallback="full"
                    context={inColumn ? { ...context, after } : context}
                />
            {:else}
                <div class="col-span-full min-w-0">
                    <SectionCard>
                        <SectionBody>
                            <GridLayout {columns}>
                                <InfolistItems
                                    components={card.components}
                                    {columns}
                                    fallback="full"
                                    context={{ ...context, nested: true }}
                                />
                            </GridLayout>
                        </SectionBody>
                    </SectionCard>
                </div>
            {/if}
        {/each}
        {#if !inColumn && after}
            <div class="col-span-full flex min-w-0 flex-col gap-3 sm:gap-5">{@render after()}</div>
        {/if}
    {:else}
        <InfolistItems components={infolist.components} {columns} fallback="full" {context} />
    {/if}
</GridLayout>
