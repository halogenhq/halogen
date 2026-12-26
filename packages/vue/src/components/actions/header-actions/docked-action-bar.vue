<script setup lang="ts">
import type { Action, ActionItem } from '@halogenhq/core';
import { headerSlots, type PrimaryChoice } from '@halogenhq/core/action-items';
import { computed } from 'vue';
import { DockedActions, usePageDock } from '@/components/patterns/page-header';
import HeaderActionBar from './header-action-bar.vue';
import type { States } from './slots';

// The bar of a page's own header. A phone leaves the page's own controls beside the title, and docks the actions at the
// bottom of the window: the main one at its width with the others in its menu, or all of them in the menu of the form's
// bar, whose Save is the main one.
const { items, states, running, choice } = defineProps<{
    items: ActionItem[];
    states: States;
    running?: string;
    choice: PrimaryChoice;
}>();
const emit = defineEmits<{ run: [action: Action, trigger: HTMLElement | null] }>();
defineSlots<{ controls?: () => unknown }>();
const docked = computed(() => (choice === 'outlined' ? 'none' : choice));
const place = usePageDock(() => !!headerSlots(items, (action) => !!states[action.name], docked.value).primary);
const bar = computed(() => ({
    items,
    states,
    running,
    choice,
    onRun: (action: Action, trigger: HTMLElement | null) => emit('run', action, trigger),
}));
</script>

<template>
    <template v-if="place">
        <DockedActions :place="place"><HeaderActionBar v-bind="bar" :choice="docked" /></DockedActions>
        <slot name="controls" />
    </template>
    <HeaderActionBar v-else v-bind="bar">
        <template v-if="$slots.controls" #controls><slot name="controls" /></template>
    </HeaderActionBar>
</template>
