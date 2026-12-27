<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// The empty state shows only on some visits, so the list's first load leaves its code out.
const DataTableEmpty = lazyPart(() => import('@/components/table/data-table-empty.vue'));
</script>

<script setup lang="ts">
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
import PartSuspense from '@/components/suspense.vue';
import { DataTableGrid } from '@/components/table/data-table-grid';
import ListCards from '@/components/table/list-cards/list-cards.vue';
import type { HeadingLevel } from '@/components/table/list-frame';
import type { GroupProps, ListTableInstance } from '@/components/table/use-list-table';
import type { RecordNesting } from '@/components/table/use-record-tree';
import type { ListRow, RowStateOf } from '@/components/table/use-rows-context';

// A list's records: as cards, or as the table's rows, with the empty state in their place.
defineProps<{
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
}>();
defineEmits<{ reset: []; table: [element: HTMLTableElement | null] }>();
</script>

<template>
    <ListCards
        v-if="cards"
        :resource="resource"
        v-bind="records"
        :is-empty="isEmpty"
        :selectable="selectable"
        :columns="columns"
        :link-column="linkColumn"
        :group-level="groupLevel"
        :is-brief="isBrief"
    >
        <template #empty>
            <PartSuspense>
                <DataTableEmpty :resource="resource" v-bind="emptyState" @reset="$emit('reset')" />
            </PartSuspense>
        </template>
    </ListCards>
    <DataTableGrid
        v-else
        :resource="resource"
        v-bind="{ ...records, ...grid }"
        :keeps-header="emptyState.narrowed || !!emptyState.tab"
        :reordering="reordering"
        @table="(element) => $emit('table', element)"
    >
        <template #empty>
            <PartSuspense>
                <DataTableEmpty :resource="resource" v-bind="emptyState" @reset="$emit('reset')" />
            </PartSuspense>
        </template>
    </DataTableGrid>
</template>
