<script setup lang="ts">
import { colorClass, type NavigationBadge } from '@halogenhq/core';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

// A labelled trigger's count follows its label inside it, as a navigation item's does. An icon button has no room for
// it, so its count sits on the corner, ringed by the card to hold over the button.
const {
    badge,
    inline,
    class: className,
} = defineProps<{ badge: NavigationBadge; inline: boolean; class?: HTMLAttributes['class'] }>();
</script>

<template>
    <span
        :class="
            cn(
                'pointer-events-none inline-flex h-4 min-w-4 items-center justify-center rounded-full px-1 text-xs font-medium tabular-nums',
                !inline && 'absolute -end-1.5 -top-1.5 ring-2 ring-card',
                colorClass(badge.color ?? 'primary', 'subtle'),
                className,
            )
        "
        >{{ badge.label }}<span v-if="badge.tooltip" class="sr-only">{{ ` ${badge.tooltip}` }}</span></span
    >
</template>
