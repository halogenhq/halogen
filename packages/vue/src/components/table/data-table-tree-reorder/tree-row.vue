<script setup lang="ts">
import type { RowState } from '@halogenhq/core/table';
import { computed, provide } from 'vue';
import { ROW } from '@/components/table/data-table-cells';
import type { CellLayout } from '@/components/table/data-table-grid/cell-layout';
import RowCells from '@/components/table/data-table-grid/row-cells.vue';
import type { ListRow } from '@/components/table/use-rows-context';
import { TableCell, TableRow } from '@/components/ui/table';
import { cn } from '@/lib/cn';
import { parts } from './parts';
import TreeHandle from './tree-handle.vue';

const { state, level } = defineProps<{
    row: ListRow;
    state: RowState;
    // The row's while a move shows, counted from 1.
    level: number;
    // The list doesn't hold its parent.
    fixed: boolean;
    layout: CellLayout;
    instructions: string;
    tint: string | undefined;
}>();
const shown = computed(() => (state.tree ? { ...state, tree: { ...state.tree, level } } : state));
provide(ROW, () => shown.value);
</script>

<template>
    <parts.Item :value="state.key">
        <template #render="{ props, children }">
            <TableRow
                data-record-row=""
                data-halogen-table-row=""
                data-halogen-state="unselected"
                :aria-level="level"
                v-bind="props"
                :class="
                    cn(
                        'tree-row relative h-10 transition-none bg-card hover:bg-card group-data-[halogen-density=comfortable]/table:h-12',
                        tint,
                    )
                "
            >
                <component :is="children" />
            </TableRow>
        </template>
        <TableCell data-halogen-table-cell="" class="w-9 pe-0">
            <TreeHandle :value="state.key" :title="state.title" :fixed="fixed" :instructions="instructions" />
        </TableCell>
        <RowCells :row="row" :layout="layout" :tint="tint" />
    </parts.Item>
</template>
