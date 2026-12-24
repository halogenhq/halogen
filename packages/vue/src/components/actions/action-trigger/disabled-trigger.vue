<script setup lang="ts">
import ActionButton from '@/components/patterns/action-button.vue';
import { Reason } from '@/components/patterns/tip';
import { cn } from '@/lib/cn';
import type { TriggerButtonProps } from './draw';

// A disabled trigger stays focusable and says why.
const { button } = defineProps<{
    button: TriggerButtonProps;
    reason: string;
    container?: HTMLElement;
}>();
</script>

<template>
    <Reason :text="reason" :container="container">
        <template #render="{ props, children }">
            <ActionButton
                v-bind="{ ...button, ...props }"
                aria-disabled="true"
                :class="cn(button.class, 'cursor-not-allowed opacity-50')"
            >
                <component :is="children" />
            </ActionButton>
        </template>
        <slot />
    </Reason>
</template>
