<script setup lang="ts">
import { provide } from 'vue';
import { SortableHandle, SortableItem } from '@/components/fields/sortable';
import { ROW, type RowState } from '@/components/table/data-table-cells';
import { TableCell, TableRow } from '@/components/ui/table';
import { cn } from '@/lib/cn';

const { state } = defineProps<{ state: RowState; instructions: string; tint: string | undefined }>();
provide(ROW, () => state);
</script>

<template>
    <SortableItem :value="state.key">
        <template #render="{ props, children }">
            <TableRow
                data-record-row=""
                data-halogen-table-row=""
                data-halogen-state="unselected"
                v-bind="props"
                :class="cn('h-10 bg-card transition-none', tint, props.class as string)"
            >
                <component :is="children" />
            </TableRow>
        </template>
        <TableCell data-halogen-table-cell="" class="w-9 pe-0">
            <SortableHandle :value="state.key" :label="state.title" :instructions="instructions" />
        </TableCell>
        <slot />
    </SortableItem>
</template>
