<script setup lang="ts">
import { recordTitle, type RecordParents, type Records, type RecordVersions, type Resource } from '@halogenhq/core';
import { recordMove, withRecordMove, type RowRules } from '@halogenhq/core/table';
import { drawnRows, treeRowsOf, treeSortableMessage, type TreeMoveDetails } from '@halogenhq/core/tree-sortable';
import { computed, h, provide } from 'vue';
import { ROW_MOVES, type RowState } from '@/components/table/data-table-cells';
import type { CellLayout } from '@/components/table/data-table-grid/cell-layout';
import type { RecordNesting } from '@/components/table/use-record-tree';
import type { ListRow, RowStateOf } from '@/components/table/use-rows-context';
import { TableBody } from '@/components/ui/table';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import { useIsBelow } from '@/lib/use-breakpoint';
import { useRecordWrite } from '@/lib/use-record-write';
import { parts } from './parts';
import RowMoves from './row-moves.vue';
import TreeRow from './tree-row.vue';

const { resource, base, rules, versions, rows, nesting } = defineProps<{
    resource: Resource;
    base: string;
    rules: RowRules;
    versions: RecordVersions;
    // Those of the closed branches too, which move with their own.
    rows: ListRow[];
    nesting: RecordNesting;
    layout: CellLayout;
    // A record's own colour, over the opaque row that moves.
    tint: (row: ListRow) => string | undefined;
    stateOf: RowStateOf;
    instructions: string;
}>();
const t = useTranslator();
const write = useRecordWrite(() => resource);
const phone = useIsBelow('sm');
const byKey = computed(() => new Map(rows.map((row) => [row.id, row])));
const value = computed(() => treeRowsOf(nesting.tree));
const message = computed(() => treeSortableMessage(t));

const titleOf = (key: string) => recordTitle(resource, byKey.value.get(key)!.original);
provide(ROW_MOVES, ({ row }: { row: RowState }) =>
    row.tree?.isParentHidden ? null : h(RowMoves, { row, nests: rules.allows(row.record, 'update'), titleOf }),
);

function move(details: TreeMoveDetails) {
    const { key, parent } = details;
    const record = byKey.value.get(key)!.original;
    if (parent !== (nesting.parents[key] ?? null) && !rules.allows(record, 'update')) {
        details.cancel();
        toast({ status: 'danger', title: t('table.tree.refused', { title: titleOf(key) }) });
        return;
    }
    const place = recordMove(nesting.tree, details);
    // The row would go out of sight under a closed one.
    if (parent !== null) nesting.toggle(parent, true);
    write({
        method: 'post',
        url: `${base}/reorderings`,
        data: () => ({ ...place, ...(versions[key] !== undefined && { version: versions[key] }) }),
        optimistic: ({ records, recordParents }) =>
            records && recordParents
                ? withRecordMove(records as Records, recordParents as RecordParents, resource.recordRouteKeyName, place)
                : {},
    });
}
</script>

<template>
    <parts.Root
        :value="value"
        :max-depth="resource.table.tree?.maxDepth ?? undefined"
        :indent="phone ? 16 : 24"
        :message="message"
        @value-change="(_, details) => move(details)"
    >
        <template #render="{ props, children }">
            <TableBody v-bind="props"><component :is="children" /></TableBody>
        </template>
        <template #default="{ state }">
            <template v-for="{ key, depth } in drawnRows(state.rows, nesting.closed, state.moving)" :key="key">
                <TreeRow
                    v-if="byKey.has(key)"
                    :row="byKey.get(key)!"
                    :state="stateOf(byKey.get(key)!)"
                    :level="depth + 1"
                    :fixed="nesting.tree.hidden.has(key)"
                    :layout="layout"
                    :instructions="instructions"
                    :tint="tint(byKey.get(key)!)"
                />
            </template>
        </template>
    </parts.Root>
</template>
