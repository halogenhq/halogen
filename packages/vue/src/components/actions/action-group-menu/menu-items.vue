<script setup lang="ts">
import { builtinName, type Action, type ActionItem, type RecordActionState } from '@halogenhq/core';
import { actionsOf } from '@halogenhq/core/action-run';
import { computed } from 'vue';
import { ActionMenuItem } from '@/components/actions/action-trigger';
import { DropdownMenuGroup, DropdownMenuLabel, DropdownMenuSeparator } from '@/components/ui/dropdown-menu';
import { sectionKey } from './context';

const {
    items,
    states,
    running,
    bulk = false,
} = defineProps<{
    items: ActionItem[];
    states: Record<string, RecordActionState>;
    running?: string;
    bulk?: boolean;
}>();
const emit = defineEmits<{ run: [action: Action] }>();
const shown = computed(() =>
    items.filter((item) =>
        'group' in item ? actionsOf(item.group).some((action) => states[action.name]) : states[item.name],
    ),
);
</script>

<template>
    <template v-for="(item, index) in shown" :key="'group' in item ? sectionKey(item) : item.name">
        <template v-if="'group' in item">
            <DropdownMenuSeparator v-if="index > 0" />
            <DropdownMenuGroup>
                <DropdownMenuLabel v-if="item.label">{{ item.label }}</DropdownMenuLabel>
                <MenuItems
                    :items="item.group"
                    :states="states"
                    :running="running"
                    :bulk="bulk"
                    @run="(action: Action) => emit('run', action)"
                />
            </DropdownMenuGroup>
            <DropdownMenuSeparator v-if="index < shown.length - 1 && !('group' in shown[index + 1])" />
        </template>
        <template v-else>
            <DropdownMenuSeparator
                v-if="index > 0 && builtinName(item) === 'delete' && !('group' in shown[index - 1])"
            />
            <ActionMenuItem
                :action="item"
                :state="states[item.name]"
                :running="running === item.name"
                :bulk="bulk"
                @run="emit('run', item)"
            />
        </template>
    </template>
</template>
