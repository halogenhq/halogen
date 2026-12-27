<script setup lang="ts">
import { SortableMove } from '@/components/fields/sortable';
import type { RowState } from '@/components/table/data-table-cells';
import RowMovesMenu from '@/components/table/row-moves-menu.vue';
import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
import { useTranslator } from '@/lib/i18n';

defineProps<{ row: RowState }>();
const t = useTranslator();
</script>

<template>
    <RowMovesMenu :title="row.title">
        <SortableMove v-for="by in [-1, 1]" :key="by" :value="row.key" :by="by">
            <template #render="{ props, state }">
                <DropdownMenuItem v-bind="props" :disabled="state.disabled">
                    {{ t(by < 0 ? 'table.reorder.move_up' : 'table.reorder.move_down') }}
                </DropdownMenuItem>
            </template>
        </SortableMove>
    </RowMovesMenu>
</template>
