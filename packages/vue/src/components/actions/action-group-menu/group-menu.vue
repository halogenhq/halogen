<script setup lang="ts">
import type { Action } from '@halogenhq/core';
import { computed, inject } from 'vue';
import { PopupContainer } from '@/components/actions/action-trigger';
import { Tip } from '@/components/patterns/tip';
import { DropdownMenu } from '@/components/ui/dropdown-menu';
import { useTranslator } from '@/lib/i18n';
import { SHARED_MENUS, type ActionGroupMenuProps, type MenuTarget } from './context';
import GroupTrigger from './group-trigger.vue';
import MenuContent from './menu-content.vue';
import MenuItems from './menu-items.vue';

const {
    group,
    states,
    running,
    bulk = false,
    joined = false,
    inline = false,
    row,
    title,
} = defineProps<ActionGroupMenuProps>();
const emit = defineEmits<{ run: [action: Action, trigger: HTMLElement | null] }>();

const t = useTranslator();
const menuOf = inject(SHARED_MENUS, () => undefined);
const shared = computed(() => menuOf(group));
const popups = inject(PopupContainer, () => null);
const container = computed(() => popups() ?? undefined);

// Filled as the trigger mounts, so that a menu that rows share reads it as it opens.
const trigger: { current: HTMLElement | null } = { current: null };
const target = computed((): MenuTarget | undefined => (row === undefined ? undefined : { row, trigger }));

const view = computed(() => group.view ?? (bulk ? 'button' : 'iconButton'));
const label = computed(() => {
    if (group.label) return group.label;
    if (bulk) return t('table.actions.open_bulk');
    return title ? t('table.actions.open_for', { title }) : t('table.actions.open');
});
// An icon button shows the group's own label or tooltip as its tooltip; the default "Open actions" needs none.
const tooltip = computed(() => group.tooltip ?? (view.value === 'iconButton' ? group.label : undefined));
const opener = computed(() => ({
    group,
    view: view.value,
    label: label.value,
    joined,
    inline,
    controller: shared.value,
    payload: target.value,
    onElement: (element: HTMLElement | null) => (trigger.current = element),
}));
</script>

<template>
    <template v-if="shared">
        <Tip v-if="tooltip" :text="tooltip" :container="container">
            <template #render="{ props }"><GroupTrigger v-bind="{ ...props, ...opener }" /></template>
        </Tip>
        <GroupTrigger v-else v-bind="opener" />
    </template>
    <DropdownMenu v-else>
        <Tip v-if="tooltip" :text="tooltip" :container="container">
            <template #render="{ props }"><GroupTrigger v-bind="{ ...props, ...opener }" /></template>
        </Tip>
        <GroupTrigger v-else v-bind="opener" />
        <MenuContent :group="group" :container="container">
            <MenuItems
                :items="group.group"
                :states="states"
                :running="running"
                :bulk="bulk"
                @run="(action) => emit('run', action, trigger.current)"
            />
        </MenuContent>
    </DropdownMenu>
</template>
