<script setup lang="ts">
import type { ActionGroup, ActionView } from '@halogenhq/core';
import { MoreHorizontalIcon } from '@lucide/vue';
import type { MenuController } from '@ui-sdk/vue/menu';
import { onBeforeUnmount, onMounted, onUpdated, useTemplateRef } from 'vue';
import { TriggerContent } from '@/components/actions/action-trigger';
import Icon from '@/components/icon.vue';
import ActionButton from '@/components/patterns/action-button.vue';
import { DropdownMenuTrigger } from '@/components/ui/dropdown-menu';
import { elementOf } from '@/lib/element-of';
import { useIsHydrated } from '@/lib/use-hydrated';
import type { MenuTarget } from './context';

const { group, view, label, onElement } = defineProps<{
    group: ActionGroup;
    view: ActionView;
    label: string;
    joined: boolean;
    inline: boolean;
    controller?: MenuController<MenuTarget>;
    payload?: MenuTarget;
    onElement: (element: HTMLElement | null) => void;
}>();
// The server draws a trigger of no menu, whose place comes after the rows, as the browser first does.
const isHydrated = useIsHydrated();
const button = useTemplateRef('button');
const note = () => onElement(elementOf(button.value));
onMounted(note);
onUpdated(note);
onBeforeUnmount(() => onElement(null));
</script>

<template>
    <DropdownMenuTrigger :controller="isHydrated ? controller : undefined" :payload="payload">
        <template #render="{ props, children }">
            <ActionButton
                ref="button"
                :view="view"
                :size="group.size"
                :color="group.color"
                :outlined="group.outlined"
                :joined="joined"
                :inline="inline"
                :aria-label="view === 'iconButton' || group.labeledFrom ? label : undefined"
                v-bind="props"
            >
                <component :is="children" />
            </ActionButton>
        </template>
        <TriggerContent :view="view" :look="group" :label="label">
            <template v-if="group.icon || view === 'iconButton'" #icon>
                <Icon v-if="group.icon" :name="group.icon" />
                <MoreHorizontalIcon v-else />
            </template>
        </TriggerContent>
    </DropdownMenuTrigger>
</template>
