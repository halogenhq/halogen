<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // A grouped list's group rows load with the first list that has groups.
    const DataTableGroupRow = lazyPart(
        () => import('@/components/table/data-table-group-row/data-table-group-row.svelte'),
        'DataTableGroupRow',
    );
    const GroupSummary = lazyPart(
        () => import('@/components/table/data-table-summary/group-summary.svelte'),
        'GroupSummary',
    );
    const DataTableSummaryRow = lazyPart(
        () => import('@/components/table/data-table-summary/data-table-summary-row.svelte'),
        'DataTableSummaryRow',
    );
</script>

<script lang="ts">
    import type { Column, ColumnSummaries, RecordGroup, Resource } from '@halogenhq/core';
    import { groupId, groupSummaryPlace, type GroupedRows, type RowState } from '@halogenhq/core/table';
    import type { Snippet } from 'svelte';
    import Suspense from '@/components/suspense.svelte';
    import { useRows } from '@/components/table/data-table-cells';
    import { RecordRows } from '@/components/table/data-table-row';
    import type { SummaryCell } from '@/components/table/data-table-summary/summaries';
    import type { GroupProps } from '@/components/table/use-list-table.svelte';
    import type { ListRow, RowStateOf } from '@/components/table/use-rows-context.svelte';
    import { TableCell, TableRow } from '@/components/ui/table';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import type { CellLayout } from './cell-styles';
    import PlainGroupRow from './plain-group-row.svelte';
    import RecordTableRow from './record-table-row.svelte';
    import SkeletonRows from './skeleton-rows.svelte';

    // While a visit loads the next records, the rows stay, dimmed, rather than jump to placeholders.
    let {
        runs,
        stateOf,
        rowIndexes,
        layout,
        isCollapsed,
        summarized,
        resource,
        hasRows,
        loading,
        groupProps,
        summaryCells,
        onBranchToggle,
        empty,
    }: {
        resource: Resource;
        runs: GroupedRows<ListRow>[];
        hasRows: boolean;
        loading: boolean;
        stateOf: RowStateOf;
        // The place of each shown row by row id, which the keyboard moves along.
        rowIndexes: Map<string, number>;
        layout: CellLayout;
        groupProps: (group: RecordGroup) => GroupProps;
        isCollapsed: (group: RecordGroup | null) => boolean;
        summaryCells: SummaryCell[];
        summarized: Column[];
        // Opens and closes a branch of a tree.
        onBranchToggle?: (key: string, open: boolean) => void;
        empty?: Snippet;
    } = $props();

    const rows = useRows();
    const t = useTranslator();
    // The props come in one object, so a row that read this one would draw again as any of them changed.
    const cellLayout = $derived(layout);

    type Drawn = { row: ListRow; state: RowState; index: number };

    // TanStack builds each row anew with each visit's records, and its cells show what `state` and `layout` hold, so a row
    // whose state, place and columns stay is the one drawn before.
    let drawnFor: CellLayout | undefined;
    let previous: Map<string, Drawn> | undefined;
    const drawn = $derived.by(() => {
        const held = drawnFor === layout ? previous : undefined;
        drawnFor = layout;
        const next = new Map<string, Drawn>();
        for (const run of runs) {
            for (const row of run.rows) {
                const [state, index, before] = [stateOf(row), rowIndexes.get(row.id) ?? 0, held?.get(row.id)];
                next.set(
                    row.id,
                    before && before.state === state && before.index === index ? before : { row, state, index },
                );
            }
        }
        previous = next;
        return next;
    });
    const summaryPlace = (group: RecordGroup) => groupSummaryPlace(group, summarized, isCollapsed(group));
</script>

<RecordRows
    class={cn(loading && 'opacity-60 transition-opacity duration-100')}
    onRowToggle={rows.selection.toggleRow}
    {onBranchToggle}
>
    {#if hasRows}
        {#each runs as run, runIndex (run.group ? groupId(run.group) : `rows-${runIndex}`)}
            {#if run.group}
                {#snippet summary()}
                    <Suspense>
                        <GroupSummary
                            class="ms-0 justify-start"
                            columns={summarized}
                            values={run.group?.summaries as ColumnSummaries}
                        />
                        {#snippet failed()}{/snippet}
                    </Suspense>
                {/snippet}
                <Suspense>
                    <DataTableGroupRow
                        columns={layout.columns.length}
                        {...groupProps(run.group)}
                        summary={summaryPlace(run.group) === 'heading' ? summary : undefined}
                    />
                    {#snippet fallback()}
                        <PlainGroupRow columns={layout.columns.length} title={groupProps(run.group!).title} />
                    {/snippet}
                    {#snippet failed()}
                        <PlainGroupRow columns={layout.columns.length} title={groupProps(run.group!).title} />
                    {/snippet}
                </Suspense>
            {/if}
            {#if !isCollapsed(run.group)}
                <!-- By the row drawn, which a row that leaves keeps until it is gone. -->
                {#each run.rows.map((row) => drawn.get(row.id)!) as item (item.row.id)}
                    <RecordTableRow drawn={item} layout={cellLayout} />
                {/each}
            {/if}
            {#if run.group && summaryPlace(run.group) === 'row'}
                <Suspense>
                    <DataTableSummaryRow
                        cells={summaryCells}
                        schemaColumns={layout.schemaColumns}
                        heading={groupProps(run.group).title}
                        values={run.group.summaries as ColumnSummaries}
                    />
                    {#snippet failed()}{/snippet}
                </Suspense>
            {/if}
        {/each}
    {:else if loading}
        <SkeletonRows
            columns={layout.columns.length}
            label={t('table.loading', { label: resource.pluralModelLabel })}
        />
    {:else}
        <TableRow class="hover:bg-transparent">
            <TableCell class="p-0 whitespace-normal" colspan={layout.columns.length}>
                <!-- In the middle of the table's box, however wide the columns are. -->
                <div class="sticky start-0 w-[100cqw] p-2">{@render empty?.()}</div>
            </TableCell>
        </TableRow>
    {/if}
</RecordRows>
