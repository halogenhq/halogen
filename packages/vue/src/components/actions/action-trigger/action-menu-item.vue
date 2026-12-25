<script setup lang="ts">
import { colorClass, type Action, type RecordActionState } from '@halogenhq/core';
import { onRecord } from '@halogenhq/core/action-items';
import { computed } from 'vue';
import { startsAction } from '@/components/actions/action-chunks';
import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
import { useIsPanelUrl } from '@/lib/use-is-panel-url';
import { linkOf } from './context';
import MenuItemContent from './menu-item-content.vue';

const {
    action: schema,
    state,
    running,
    bulk = false,
} = defineProps<{ action: Action; state: RecordActionState; running: boolean; bulk?: boolean }>();
// The menu closes on run, so the focus returns to its trigger.
const emit = defineEmits<{ run: [] }>();

const isPanelUrl = useIsPanelUrl();
const action = computed(() => onRecord(schema, state));
const look = computed(() => {
    const { color } = action.value;
    return {
        variant: color === 'danger' ? ('destructive' as const) : ('default' as const),
        class: color && color !== 'danger' ? colorClass(color, 'text') : undefined,
    };
});
const link = computed(() =>
    state.url && !state.disabled && !action.value.inModal ? linkOf(state.url, action.value, isPanelUrl) : undefined,
);
</script>

<template>
    <DropdownMenuItem v-if="link" v-bind="look">
        <template #render="{ props, children }">
            <component :is="link[0]" v-bind="{ ...props, ...link[1] }"><component :is="children" /></component>
        </template>
        <MenuItemContent :action="action" :state="state" :running="running" :bulk="bulk" />
    </DropdownMenuItem>
    <DropdownMenuItem
        v-else
        v-bind="{ ...look, ...startsAction(schema) }"
        :disabled="state.disabled === true || running"
        @select="() => emit('run')"
    >
        <MenuItemContent :action="action" :state="state" :running="running" :bulk="bulk" />
    </DropdownMenuItem>
</template>
