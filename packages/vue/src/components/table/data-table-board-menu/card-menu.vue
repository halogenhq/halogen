<script setup lang="ts">
import type { ActionGroup } from '@halogenhq/core';
import type { BoardLane } from '@halogenhq/core/board';
import type { RowState } from '@/components/table/data-table-cells';
import { DropdownMenu, DropdownMenuContent } from '@/components/ui/dropdown-menu';
import CardMenuItems from './card-menu-items.vue';
import type { CardMenuController, CardTarget } from './controller';

// One menu for the board, which each card's trigger opens on its own record: its actions, and what a drag does for a
// user who can't drag.
const { cards } = defineProps<{
    controller: CardMenuController;
    // A phone's window shows it as a bottom sheet, where the columns take the menu's place.
    sheet: boolean;
    cards: Map<string, RowState>;
    // Every action of a record.
    actions: ActionGroup;
    // Every column, those that a filter hides too.
    lanes: BoardLane[];
    laneOf: (state: RowState) => string;
    canMove: (state: RowState) => boolean;
}>();
const emit = defineEmits<{ move: [key: string, to: string] }>();
function opened(payload: unknown) {
    const target = payload as CardTarget | undefined;
    const state = target && cards.get(target.key);
    return state && { state, trigger: target.trigger };
}
</script>

<template>
    <DropdownMenu :controller="controller" :presentation="sheet ? 'sheet' : 'popover'">
        <DropdownMenuContent align="end" class="responsive-dialog data-[presentation=popover]:w-max! text-start">
            <template #default="{ state: menu }">
                <CardMenuItems
                    v-if="opened(menu.payload)"
                    v-bind="opened(menu.payload)!"
                    :sheet="sheet"
                    :actions="actions"
                    :lanes="lanes"
                    :lane-of="laneOf"
                    :can-move="canMove"
                    @move="(key, to) => emit('move', key, to)"
                />
            </template>
        </DropdownMenuContent>
    </DropdownMenu>
</template>
