<script setup lang="ts">
import type { Column } from '@halogenhq/core';
import type { RowState } from '@halogenhq/core/table';
import { computed } from 'vue';
import BoardCard from '@/components/table/data-table-board-card/board-card.vue';
import type { CardMenuController } from '@/components/table/data-table-board-menu/controller';
import { useRows } from '@/components/table/data-table-cells';
import { cn } from '@/lib/cn';
import { useSnapshot } from '@/lib/use-snapshot';
import { Item } from './parts';

const { state, isFixed, ordered } = defineProps<{
    state: RowState;
    // The key of the column that it stands in, and its place there.
    column: string;
    index: number;
    label: string;
    // It keeps to its column.
    isFixed: boolean;
    ordered: boolean;
    factsId: string;
    instructions: string;
    controller: CardMenuController;
    columns: Column[];
    linkColumn: string | undefined;
}>();
const rows = useRows();
const movable = computed(() => ordered || !isFixed);
const selected = useSnapshot(rows.selection, ({ keys }) => keys.has(state.key));
</script>

<template>
    <Item
        :value="state.key"
        :column="column"
        :index="index"
        :label="label"
        :disabled="!movable"
        :fixed="isFixed"
        :data-record-row="state.key"
        :aria-label="label"
        :aria-describedby="factsId"
        :aria-rowindex="index + 1"
        :aria-selected="state.canSelect ? selected : undefined"
        :class="
            cn(
                'rounded-lg focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-ring data-dragging:opacity-40 data-drag-preview:opacity-100 data-drag-preview:shadow-lg data-moving:outline-2 data-moving:outline-offset-1 data-moving:outline-ring',
                movable && 'pointer-fine:cursor-grab pointer-fine:select-none',
            )
        "
    >
        <BoardCard
            :state="state"
            :facts-id="factsId"
            :label="label"
            :columns="columns"
            :link-column="linkColumn"
            :controller="controller"
            :is-movable="movable"
            :is-fixed="isFixed"
            :instructions="instructions"
        />
    </Item>
</template>
