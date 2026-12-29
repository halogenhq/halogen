<script setup lang="ts">
import type { ActionView } from '@halogenhq/core';
import { LABELED_FROM } from '@halogenhq/core/action-items';
import { cn } from '@/lib/cn';
import type { TriggerStyle } from './context';
import CountBadge from './count-badge.vue';

const { view, look, label } = defineProps<{ view: ActionView; look: TriggerStyle; label: string }>();
defineSlots<{
    icon?: () => unknown;
    // In place of the look's.
    badge?: () => unknown;
}>();
</script>

<template>
    <slot v-if="look.iconPosition !== 'after'" name="icon" />
    <span
        v-if="view !== 'iconButton'"
        :class="cn(view === 'button' && 'truncate', look.labeledFrom && $slots.icon && LABELED_FROM[look.labeledFrom])"
        >{{ label }}</span
    >
    <slot v-if="look.iconPosition === 'after'" name="icon" />
    <slot name="badge">
        <CountBadge v-if="look.badge" :badge="look.badge" :inline="view !== 'iconButton'" />
    </slot>
</template>
