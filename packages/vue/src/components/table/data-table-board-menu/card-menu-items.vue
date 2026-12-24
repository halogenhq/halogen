<script setup lang="ts">
import { colorClass, type ActionGroup } from '@halogenhq/core';
import type { BoardLane } from '@halogenhq/core/board';
import { isSelecting } from '@halogenhq/core/table';
import { computed } from 'vue';
import { RowMenuItems } from '@/components/actions/record-actions';
import Icon from '@/components/icon.vue';
import { useRows, type RowState } from '@/components/table/data-table-cells';
import {
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuRadioGroup,
    DropdownMenuRadioItem,
    DropdownMenuSeparator,
    DropdownMenuSub,
    DropdownMenuSubContent,
    DropdownMenuSubTrigger,
} from '@/components/ui/dropdown-menu';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import type { CardTarget } from './controller';

const { state, canMove } = defineProps<{
    state: RowState;
    trigger: CardTarget['trigger'];
    sheet: boolean;
    actions: ActionGroup;
    lanes: BoardLane[];
    laneOf: (state: RowState) => string;
    canMove: (state: RowState) => boolean;
}>();
const emit = defineEmits<{ move: [key: string, to: string] }>();
const rows = useRows();
const t = useTranslator();
const hasActions = computed(() => Object.keys(state.actions).length > 0);
// Once a card is selected, each has its checkbox.
const selects = computed(
    () => state.canSelect && matchMedia('(pointer: coarse)').matches && !isSelecting(rows.selection.getSnapshot()),
);
const moves = computed(() => canMove(state));
</script>

<template>
    <DropdownMenuGroup v-if="selects || moves">
        <DropdownMenuItem v-if="selects" @select="rows.selection.toggleRow(state.key)">
            {{ t('table.board.select') }}
        </DropdownMenuItem>
        <DropdownMenuSub v-if="moves">
            <DropdownMenuSubTrigger :class="cn(sheet && 'data-open:[&>svg]:rotate-90!')">
                {{ t('table.board.move_to') }}
            </DropdownMenuSubTrigger>
            <DropdownMenuSubContent
                class="responsive-dialog data-[presentation=sheet]:p-0 data-[presentation=sheet]:shadow-none data-[presentation=sheet]:ring-0"
            >
                <DropdownMenuRadioGroup
                    :value="laneOf(state)"
                    @update:value="(to: unknown) => emit('move', state.key, String(to))"
                >
                    <DropdownMenuRadioItem v-for="lane in lanes" :key="lane.key" :value="lane.key" close-on-select>
                        <Icon
                            v-if="lane.icon"
                            :name="lane.icon"
                            aria-hidden="true"
                            :class="cn('size-4 shrink-0', colorClass(lane.color ?? 'gray', 'text'))"
                        />
                        {{ lane.label ?? t('table.board.blank') }}
                    </DropdownMenuRadioItem>
                </DropdownMenuRadioGroup>
            </DropdownMenuSubContent>
        </DropdownMenuSub>
    </DropdownMenuGroup>
    <DropdownMenuSeparator v-if="hasActions && (selects || moves)" />
    <RowMenuItems v-if="hasActions" v-bind="rows.actionsOf(state)" :group="actions" :trigger="trigger" />
</template>
