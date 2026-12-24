<script setup lang="ts">
import type { ActionGroup } from '@halogenhq/core';
import { createMenuController } from '@ui-sdk/vue/menu';
import { computed, provide, toRaw } from 'vue';
import { DropdownMenu } from '@/components/ui/dropdown-menu';
import { SHARED_MENUS, type MenuTarget } from './context';
import MenuContent from './menu-content.vue';

// One menu for each of `groups`, which the rows in the default slot share. Its `items` are drawn as the table renders,
// so an open menu follows its row.
const { groups } = defineProps<{ groups: ActionGroup[] }>();
defineSlots<{
    default?: () => unknown;
    items: (scope: { group: ActionGroup; target: MenuTarget }) => unknown;
}>();

// By their place, so that a menu stays open when a visit brings the groups anew.
const count = computed(() => groups.length);
const controllers = computed(() => Array.from({ length: count.value }, () => createMenuController<MenuTarget>()));
const shared = computed(() => new Map(groups.map((group, index) => [toRaw(group), controllers.value[index]])));
provide(SHARED_MENUS, (group) => shared.value.get(toRaw(group)));
</script>

<template>
    <slot />
    <DropdownMenu v-for="(group, index) in groups" :key="index" :controller="controllers[index]">
        <MenuContent v-slot="{ state }" :group="group">
            <slot v-if="state.payload" name="items" :group="group" :target="state.payload as MenuTarget" />
        </MenuContent>
    </DropdownMenu>
</template>
