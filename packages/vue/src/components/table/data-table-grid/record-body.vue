<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// A grouped list's group rows load with the first list that has groups.
const DataTableGroupRow = lazyPart(() => import('@/components/table/data-table-group-row/data-table-group-row.vue'));
const GroupSummary = lazyPart(() => import('@/components/table/data-table-summary/group-summary.vue'));
const DataTableSummaryRow = lazyPart(() => import('@/components/table/data-table-summary/data-table-summary-row.vue'));
</script>

<script setup lang="ts">
import type { Column, ColumnSummaries, RecordGroup, Resource } from '@halogenhq/core';
import { groupId, groupSummaryPlace, type GroupedRows, type RowState } from '@halogenhq/core/table';
import { computed } from 'vue';
import PartSuspense from '@/components/suspense.vue';
import { useRows } from '@/components/table/data-table-cells';
import { RecordRows } from '@/components/table/data-table-row';
import type { SummaryCell } from '@/components/table/data-table-summary/summaries';
import type { GroupProps } from '@/components/table/use-list-table';
import type { ListRow, RowStateOf } from '@/components/table/use-rows-context';
import { TableCell, TableRow } from '@/components/ui/table';
import { useTranslator } from '@/lib/i18n';
import { cn } from '@/lib/cn';
import type { CellLayout } from './cell-layout';
import PlainGroupRow from './plain-group-row.vue';
import RecordTableRow from './record-table-row.vue';
import SkeletonRows from './skeleton-rows.vue';

// While a visit loads the next records, the rows stay, dimmed, rather than jump to placeholders.
const { runs, stateOf, rowIndexes, layout, isCollapsed, summarized } = defineProps<{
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
}>();
defineSlots<{ empty?: () => unknown }>();
const rows = useRows();
const t = useTranslator();

type Drawn = { row: ListRow; state: RowState; index: number };

// TanStack builds each row anew with each visit's records, and its cells show what `state` and `layout` hold, so a row
// whose state, place and columns stay is the one drawn before.
let drawnFor: CellLayout | undefined;
const drawn = computed((previous?: Map<string, Drawn>) => {
    const held = drawnFor === layout ? previous : undefined;
    drawnFor = layout;
    const next = new Map<string, Drawn>();
    for (const run of runs) {
        for (const row of run.rows) {
            const [state, index, before] = [stateOf(row), rowIndexes.get(row.id) ?? 0, held?.get(row.id)];
            next.set(row.id, before?.state === state && before.index === index ? before : { row, state, index });
        }
    }
    return next;
});
const summaryPlace = (group: RecordGroup) => groupSummaryPlace(group, summarized, isCollapsed(group));
</script>

<template>
    <RecordRows
        :class="cn(loading && 'opacity-60 transition-opacity duration-100')"
        :has-branches="!!onBranchToggle"
        @row-toggle="rows.selection.toggleRow"
        @branch-toggle="(key, open) => onBranchToggle?.(key, open)"
    >
        <template v-if="hasRows">
            <template v-for="(run, runIndex) in runs" :key="run.group ? groupId(run.group) : `rows-${runIndex}`">
                <PartSuspense v-if="run.group">
                    <DataTableGroupRow :columns="layout.columns.length" v-bind="groupProps(run.group)">
                        <template v-if="summaryPlace(run.group) === 'heading'" #summary>
                            <PartSuspense>
                                <GroupSummary
                                    :columns="summarized"
                                    :values="run.group.summaries as ColumnSummaries"
                                    class="ms-0 justify-start"
                                />
                                <template #failed />
                            </PartSuspense>
                        </template>
                    </DataTableGroupRow>
                    <template #fallback>
                        <PlainGroupRow
                            :columns="layout.columns.length"
                            :title="groupProps(run.group).title"
                            :collapsible="groupProps(run.group).collapsible"
                        />
                    </template>
                    <template #failed>
                        <PlainGroupRow
                            :columns="layout.columns.length"
                            :title="groupProps(run.group).title"
                            :collapsible="groupProps(run.group).collapsible"
                        />
                    </template>
                </PartSuspense>
                <template v-if="!isCollapsed(run.group)">
                    <RecordTableRow
                        v-for="row in run.rows"
                        :key="row.id"
                        :drawn="drawn.get(row.id)!"
                        :layout="layout"
                    />
                </template>
                <PartSuspense v-if="run.group && summaryPlace(run.group) === 'row'">
                    <DataTableSummaryRow
                        :cells="summaryCells"
                        :schema-columns="layout.schemaColumns"
                        :heading="groupProps(run.group).title"
                        :values="run.group.summaries as ColumnSummaries"
                    />
                    <template #failed />
                </PartSuspense>
            </template>
        </template>
        <SkeletonRows
            v-else-if="loading"
            :columns="layout.columns.length"
            :label="t('table.loading', { label: resource.pluralModelLabel })"
        />
        <TableRow v-else class="hover:bg-transparent">
            <TableCell :colspan="layout.columns.length" class="p-0 whitespace-normal">
                <!-- In the middle of the table's box, however wide the columns are. -->
                <div class="sticky start-0 w-[100cqw] p-2"><slot name="empty" /></div>
            </TableCell>
        </TableRow>
    </RecordRows>
</template>
