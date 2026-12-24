<script setup lang="ts">
import { colorClass, type Color } from '@halogenhq/core';
import type { HTMLAttributes } from 'vue';
import { Badge } from '@/components/ui/badge';
import { cn } from '@/lib/cn';

// The registry's badge in a schema colour: a record's short state, or a count. It never wraps, and a long state ends in
// an ellipsis within its cell or card.
const {
    color = 'gray',
    solid = false,
    class: className,
} = defineProps<{
    color?: Color;
    // Fills the badge, whose tint has too little contrast on another fill, such as a tab bar's.
    solid?: boolean;
    class?: HTMLAttributes['class'];
}>();
defineSlots<{ default?: () => unknown; icon?: () => unknown }>();
</script>

<template>
    <Badge
        :variant="color === 'danger' && !solid ? 'destructive' : 'secondary'"
        data-halogen-badge=""
        :data-halogen-color="color"
        :class="
            cn(
                'max-w-full',
                color !== 'gray' && (solid || color !== 'danger') && colorClass(color, solid ? 'solid' : 'subtle'),
                className,
            )
        "
    >
        <slot name="icon" />
        <span class="min-w-0 truncate"><slot /></span>
    </Badge>
</template>
