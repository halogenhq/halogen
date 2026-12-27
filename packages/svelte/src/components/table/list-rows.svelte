<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // The empty state shows only on some visits, so the list's first load leaves its code out.
    const DataTableEmpty = lazyPart(() => import('@/components/table/data-table-empty.svelte'), 'DataTableEmpty');
</script>

<script lang="ts">
    import type {
        ActionItem,
        Column,
        RecordActionState,
        RecordGroup,
        RecordVersions,
        Resource,
        TableLayout,
    } from '@halogenhq/core';
    import type { GroupedRows, RowRules } from '@halogenhq/core/table';
    import Suspense from '@/components/suspense.svelte';
    import { DataTableGrid } from '@/components/table/data-table-grid';
    import ListCards from '@/components/table/list-cards/list-cards.svelte';
    import type { HeadingLevel } from '@/components/table/list-frame';
    import type { GroupProps, ListTableInstance } from '@/components/table/use-list-table.svelte';
    import type { RecordNesting } from '@/components/table/use-record-tree.svelte';
    import type { ListRow, RowStateOf } from '@/components/table/use-rows-context.svelte';

    // A list's records: as cards, or as the table's rows, with the empty state in their place.
    let {
        cards,
        isEmpty,
        selectable,
        columns,
        linkColumn,
        groupLevel,
        isBrief,
        reordering,
        resource,
        records,
        grid,
        emptyState,
        onReset,
        onTable,
    }: {
        cards: boolean;
        isEmpty: boolean;
        selectable: boolean;
        // The shown columns, which a card lists, and the one whose value links its record.
        columns: Column[];
        linkColumn: string | undefined;
        groupLevel: HeadingLevel;
        isBrief?: boolean;
        reordering: { base: string; rules: RowRules; versions: RecordVersions } | undefined;
        resource: Resource;
        // What the rows and the cards both show.
        records: {
            runs: GroupedRows<ListRow>[];
            loading: boolean;
            stateOf: RowStateOf;
            groupProps: (group: RecordGroup) => GroupProps;
            isCollapsed: (group: RecordGroup | null) => boolean;
        };
        grid: {
            table: ListTableInstance;
            layout: TableLayout;
            schemaColumns: Map<string, Column>;
            recordTitleColumn: string | undefined;
            pinning: { start: string[]; end: string[] };
            levels: number;
            rowIndexes: Map<string, number>;
            nesting: RecordNesting | undefined;
        };
        emptyState: {
            narrowed: boolean;
            tab: string | undefined;
            isBlank: boolean;
            canCreate: boolean;
            isSimple: boolean;
            headerActions: ActionItem[];
            states: Record<string, RecordActionState>;
        };
        onReset: () => void;
        onTable: (element: HTMLTableElement | null) => void;
    } = $props();
</script>

{#snippet empty()}
    <Suspense><DataTableEmpty {resource} {...emptyState} {onReset} /></Suspense>
{/snippet}

{#if cards}
    <ListCards {resource} {...records} {isEmpty} {selectable} {columns} {linkColumn} {groupLevel} {isBrief} {empty} />
{:else}
    <DataTableGrid
        {resource}
        {...records}
        {...grid}
        keepsHeader={emptyState.narrowed || !!emptyState.tab}
        {reordering}
        {onTable}
        {empty}
    />
{/if}
