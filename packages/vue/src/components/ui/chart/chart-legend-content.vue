<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';
import { useChart } from './context';

const {
    hideIcon = false,
    verticalAlign = 'bottom',
    class: className,
} = defineProps<{
    hideIcon?: boolean;
    verticalAlign?: 'top' | 'bottom';
    class?: HTMLAttributes['class'];
}>();
const { config } = useChart();
</script>

<template>
    <div :class="cn('flex items-center justify-center gap-4', verticalAlign === 'top' ? 'pb-3' : 'pt-3', className)">
        <div
            v-for="(item, key) in config"
            :key="key"
            class="flex items-center gap-1.5 [&>svg]:h-3 [&>svg]:w-3 [&>svg]:text-muted-foreground"
        >
            <component :is="item.icon" v-if="item.icon && !hideIcon" />
            <div v-else class="h-2 w-2 shrink-0 rounded-[2px]" :style="{ backgroundColor: `var(--color-${key})` }" />
            {{ item.label }}
        </div>
    </div>
</template>
