<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // A list's cards, on a phone or for a columns layout, load as they first show.
    const DataTableCards = lazyPart(
        () => import('@/components/table/data-table-cards/data-table-cards.svelte'),
        'DataTableCards',
    );
    const DataTableGroupHeading = lazyPart(
        () => import('@/components/table/data-table-group-row/data-table-group-heading.svelte'),
        'DataTableGroupHeading',
    );
    // As the table's rows of summaries do, with the first list whose columns summarize their values.
    const GroupSummary = lazyPart(
        () => import('@/components/table/data-table-summary/group-summary.svelte'),
        'GroupSummary',
    );
    const CardsSummary = lazyPart(
        () => import('@/components/table/data-table-summary/cards-summary.svelte'),
        'CardsSummary',
    );
    const CardsFooterSummary = lazyPart(
        () => import('@/components/table/data-table-summary/cards-footer-summary.svelte'),
        'CardsFooterSummary',
    );
</script>

<script lang="ts">
    import type { Column, ColumnSummaries, RecordGroup, Resource } from '@halogenhq/core';
    import { groupId, summarizers, type GroupedRows } from '@halogenhq/core/table';
    import { getContext, type Snippet } from 'svelte';
    import Suspense from '@/components/suspense.svelte';
    import type { FooterSummaries } from '@/components/table/data-table-summary';
    import { SUMMARIES } from '@/components/table/late-props';
    import { useIsOnCard, type HeadingLevel } from '@/components/table/list-frame';
    import type { GroupProps } from '@/components/table/use-list-table.svelte';
    import type { ListRow, RowStateOf } from '@/components/table/use-rows-context.svelte';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import CardsLoading from './cards-loading.svelte';

    // A list's records as cards, in place of the table's rows.
    let {
        resource,
        columns,
        isCollapsed,
        stateOf,
        runs,
        isEmpty,
        selectable,
        loading,
        linkColumn,
        groupProps,
        groupLevel,
        isBrief,
        empty,
    }: {
        resource: Resource;
        stateOf: RowStateOf;
        runs: GroupedRows<ListRow>[];
        isEmpty: boolean;
        selectable: boolean;
        loading: boolean;
        columns: Column[];
        linkColumn: string | undefined;
        isCollapsed: (group: RecordGroup | null) => boolean;
        groupProps: (group: RecordGroup) => GroupProps;
        // Under the heading that the cards stand under, the page's or the table's own.
        groupLevel: HeadingLevel;
        isBrief?: boolean;
        empty?: Snippet;
    } = $props();

    const t = useTranslator();
    const summaries = getContext<() => FooterSummaries | null | undefined>(SUMMARIES);
    const footer = $derived(summaries?.());
    const isOnCard = useIsOnCard();
    // One record to a line needs no boxes on the list's card, which rules part.
    const isLines = $derived(isOnCard && !resource.table.contentGrid && !resource.table.columnsLayout?.length);
    const loadingLabel = $derived(t('table.loading', { label: resource.pluralModelLabel }));
    const summarized = $derived(columns.filter((column) => summarizers(column).length > 0));
    const isSummed = (group: RecordGroup) =>
        summarized.length > 0 && !!group.summaries && Object.keys(group.summaries).length > 0;
    // As in the table, a single column's summary and a collapsed group's are in the group's heading.
    const isInHeading = (group: RecordGroup) => summarized.length === 1 || isCollapsed(group);
</script>

{#if isEmpty && loading}
    <CardsLoading label={loadingLabel} />
{:else if isEmpty}
    <div class={isOnCard ? 'border-t' : 'rounded-md border'}>{@render empty?.()}</div>
{:else}
    {#snippet body()}
        <Suspense>
            {#each runs as run, index (run.group ? groupId(run.group) : `rows-${index}`)}
                {#if run.group}
                    {#snippet summary()}
                        <Suspense>
                            <GroupSummary columns={summarized} values={run.group?.summaries as ColumnSummaries} />
                        </Suspense>
                    {/snippet}
                    <DataTableGroupHeading
                        level={groupLevel}
                        isBand={isLines}
                        {...groupProps(run.group)}
                        summary={isSummed(run.group) && isInHeading(run.group) ? summary : undefined}
                    />
                {/if}
                {#if !isCollapsed(run.group)}
                    <DataTableCards
                        label={run.group
                            ? groupProps(run.group).title
                            : (resource.table.heading ?? resource.navigationLabel)}
                        cards={run.rows.map(stateOf)}
                        {columns}
                        layout={resource.table.columnsLayout}
                        grid={resource.table.contentGrid}
                        {linkColumn}
                        {selectable}
                        {loading}
                        {isLines}
                        {isBrief}
                    />
                {/if}
                {#if run.group && isSummed(run.group) && !isInHeading(run.group)}
                    <Suspense>
                        <CardsSummary
                            {columns}
                            heading={groupProps(run.group).title}
                            withoutHeading
                            values={run.group.summaries as ColumnSummaries}
                        />
                    </Suspense>
                {/if}
            {/each}
            {#if summarized.length > 0 && footer}
                <Suspense>
                    <CardsFooterSummary {columns} label={resource.pluralModelLabel} summaries={footer} />
                </Suspense>
            {/if}
            {#snippet fallback()}
                <CardsLoading label={loadingLabel} />
            {/snippet}
        </Suspense>
    {/snippet}
    {#if isOnCard}
        <div class={cn('flex flex-col border-t', !isLines && 'gap-4 p-4')}>{@render body()}</div>
    {:else}
        {@render body()}
    {/if}
{/if}
