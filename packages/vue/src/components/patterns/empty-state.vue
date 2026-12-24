<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { cn } from '@/lib/cn';

const {
    size,
    title,
    titleAs = 'h2',
    description,
    class: className,
} = defineProps<{
    // `compact` in a small region, such as a side panel or a widget.
    size?: 'compact';
    title?: string;
    // `p` where a heading names the region already.
    titleAs?: 'h2' | 'h3' | 'p';
    description?: string;
    class?: HTMLAttributes['class'];
}>();
defineSlots<{
    icon?: () => unknown;
    title?: () => unknown;
    description?: () => unknown;
    actions?: () => unknown;
    // What follows the actions, such as a render hook's content.
    end?: () => unknown;
}>();
</script>

<template>
    <Empty data-halogen-empty-state="" :class="cn(size !== 'compact' && 'py-12', className)">
        <EmptyHeader>
            <EmptyMedia v-if="$slots.icon" variant="icon" aria-hidden="true"><slot name="icon" /></EmptyMedia>
            <EmptyTitle>
                <component :is="titleAs">
                    <slot name="title">{{ title }}</slot>
                </component>
            </EmptyTitle>
            <EmptyDescription v-if="description || $slots.description">
                <slot name="description">{{ description }}</slot>
            </EmptyDescription>
        </EmptyHeader>
        <EmptyContent v-if="$slots.actions" class="flex-row flex-wrap justify-center">
            <slot name="actions" />
        </EmptyContent>
        <slot name="end" />
    </Empty>
</template>
