<script setup lang="ts">
import type { Action } from '@halogenhq/core';
import { startsAction } from '@/components/actions/action-chunks';
import ActionButton from '@/components/patterns/action-button.vue';
import type { DrawnTrigger } from './draw';
import DrawnContent from './drawn-content.vue';

const { action, trigger, running, disabled } = defineProps<{
    action: Action;
    trigger: DrawnTrigger;
    running: boolean;
    disabled: boolean;
}>();
const emit = defineEmits<{ run: [trigger: HTMLElement] }>();
</script>

<template>
    <ActionButton v-if="trigger.link" v-bind="trigger.button">
        <template #render="{ props, children }">
            <component :is="trigger.link[0]" v-bind="{ ...props, ...trigger.link[1] }">
                <component :is="children" />
            </component>
        </template>
        <DrawnContent :trigger="trigger" />
    </ActionButton>
    <ActionButton
        v-else
        v-bind="{ ...trigger.button, ...startsAction(action) }"
        :pending="running || undefined"
        :disabled="disabled"
        focusable-when-disabled
        @click="(event: MouseEvent) => emit('run', event.currentTarget as HTMLElement)"
    >
        <DrawnContent :trigger="trigger" />
    </ActionButton>
</template>
