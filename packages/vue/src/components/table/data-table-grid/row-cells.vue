<script setup lang="ts">
import { cellStyles, PINNED_CELL } from '@halogenhq/core/table';
import { FlexRender } from '@tanstack/vue-table';
import { computed } from 'vue';
import { FixedWidth } from '@/components/table/data-table-cells';
import type { ListRow } from '@/components/table/use-rows-context';
import { TableCell, TableHead } from '@/components/ui/table';
import { cn } from '@/lib/cn';
import type { CellLayout } from './cell-layout';

// `tint` is the row's, drawn over each pinned cell's own surface.
const { row, layout, tint } = defineProps<{ row: ListRow; layout: CellLayout; tint: string | undefined }>();

const cells = computed(() => {
    const { cellStyle, pinnedProps, pinnedClass, cellClass, fixedWidth } = cellStyles(layout);
    return row.getVisibleCells().map((cell) => {
        const column = layout.schemaColumns.get(cell.column.id);
        const width = column && fixedWidth(cell.column);
        const headsRow = cell.column.id === layout.recordTitleColumn;
        return {
            cell,
            width,
            tag: headsRow ? TableHead : TableCell,
            props: {
                'data-column': column && cell.column.id,
                'data-halogen-table-cell': column ? cell.column.id : '',
                'data-align': column?.alignment ?? undefined,
                'data-fluid': column && width === undefined && !column.width ? '' : undefined,
                ...(headsRow && { scope: 'row' }),
                ...pinnedProps(cell.column),
                class: cn(
                    'group/cell',
                    // The registry's header cell in a body cell's type and room.
                    headsRow && 'h-auto py-2 font-normal',
                    cellClass(cell.column),
                    pinnedClass(cell.column, 'z-2', cn(PINNED_CELL, tint)),
                ),
                style: cellStyle(cell.column),
            },
        };
    });
});
</script>

<template>
    <component :is="tag" v-for="{ cell, tag, props, width } in cells" :key="cell.id" v-bind="props">
        <FixedWidth :width="width"><FlexRender :cell="cell" /></FixedWidth>
    </component>
</template>
