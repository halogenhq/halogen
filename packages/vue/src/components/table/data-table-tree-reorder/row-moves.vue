<script setup lang="ts">
import type { RowState } from '@/components/table/data-table-cells';
import RowMovesMenu from '@/components/table/row-moves-menu.vue';
import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
import { useTranslator } from '@/lib/i18n';
import { parts } from './parts';

defineProps<{
    row: RowState;
    // Whether the user may move the row to another parent.
    nests: boolean;
    titleOf: (key: string) => string;
}>();
const t = useTranslator();

const BESIDE = [
    { to: 'up', label: 'table.reorder.move_up' },
    { to: 'down', label: 'table.reorder.move_down' },
] as const;
// Offered with the row that it goes under or leaves alone.
const NEST = [
    { to: 'in', label: 'table.tree.move_under' },
    { to: 'out', label: 'table.tree.move_out' },
] as const;
</script>

<template>
    <RowMovesMenu :title="row.title">
        <parts.Move v-for="{ to, label } in BESIDE" :key="to" :value="row.key" :to="to">
            <template #render="{ props, state }">
                <DropdownMenuItem v-bind="props" :disabled="state.disabled">{{ t(label) }}</DropdownMenuItem>
            </template>
        </parts.Move>
        <template v-if="nests">
            <parts.Move v-for="{ to, label } in NEST" :key="to" :value="row.key" :to="to">
                <template #render="{ props, state }">
                    <DropdownMenuItem v-if="state.around !== undefined" v-bind="props">
                        {{ t(label, { parent: titleOf(state.around) }) }}
                    </DropdownMenuItem>
                </template>
            </parts.Move>
        </template>
    </RowMovesMenu>
</template>
