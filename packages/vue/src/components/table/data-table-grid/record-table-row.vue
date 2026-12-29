<script setup lang="ts">
import type { RowState } from '@halogenhq/core/table';
import { computed, provide } from 'vue';
import { ROW, RowExpansionPanel, useRows } from '@/components/table/data-table-cells';
import { RecordRow } from '@/components/table/data-table-row';
import type { ListRow } from '@/components/table/use-rows-context';
import { TableCell, TableRow } from '@/components/ui/table';
import { cn } from '@/lib/cn';
import type { CellLayout } from './cell-layout';
import RowCells from './row-cells.vue';

// A record's row draws again only when what it shows changes, so a list that draws for its toolbar, a visit's loading or
// a poll leaves the rows of the records that stay: `drawn` keeps its identity while its row does.
const { drawn, layout } = defineProps<{
    drawn: { row: ListRow; state: RowState; index: number };
    layout: CellLayout;
}>();
const rows = useRows();
provide(ROW, () => drawn.state);

const isSelected = computed(() => rows.selected.keys.has(drawn.state.key));
const tree = computed(() => {
    const place = drawn.state.tree;
    return (
        place && {
            'aria-level': place.level,
            'aria-posinset': place.position,
            'aria-setsize': place.size,
            'aria-expanded': place.isBranch ? place.isOpen : undefined,
        }
    );
});
const click = (event: MouseEvent) => rows.click(event, drawn.state);
</script>

<template>
    <!-- At least the density's row height. -->
    <RecordRow
        :value="drawn.state.key"
        :index="drawn.index"
        :data-record-row="drawn.state.key"
        v-bind="tree"
        :data-state="isSelected ? 'selected' : undefined"
        data-halogen-table-row=""
        :data-halogen-state="isSelected ? 'selected' : 'unselected'"
        :aria-selected="drawn.state.canSelect ? isSelected : undefined"
        :class="
            cn(
                'group/row h-[2.5rem] group-data-[halogen-density=comfortable]/table:h-12 has-[[data-loading]]:bg-muted/50 has-[[data-row-link]]:cursor-pointer',
                rows.tint(drawn.state.record, drawn.index),
                drawn.state.clicks && 'cursor-pointer',
            )
        "
        @mousedown="click"
        @mouseup="click"
        @click="click"
    >
        <RowCells :row="drawn.row" :layout="layout" :tint="rows.tint(drawn.state.record, drawn.index, 'pinned')" />
    </RecordRow>
    <TableRow v-if="drawn.state.expanded" class="hover:bg-transparent">
        <TableCell :colspan="layout.columns.length" class="p-0"><RowExpansionPanel /></TableCell>
    </TableRow>
</template>
