<script setup lang="ts">
import type { Action } from '@halogenhq/core';
import { actionsOf } from '@halogenhq/core/action-run';
import ActionButtonGroup from './action-button-group.vue';
import type { ActionGroupMenuProps } from './context';
import GroupMenu from './group-menu.vue';

const props = defineProps<ActionGroupMenuProps>();
const emit = defineEmits<{
    // A modal that the action opens returns the focus to `trigger`.
    run: [action: Action, trigger: HTMLElement | null];
}>();
</script>

<template>
    <component
        :is="group.buttonGroup ? ActionButtonGroup : GroupMenu"
        v-if="actionsOf(group.group).some((action) => states[action.name])"
        v-bind="props"
        @run="(action: Action, trigger: HTMLElement | null) => emit('run', action, trigger)"
    />
</template>
