<script setup lang="ts">
import { computed, type HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';
import type { ChartConfig } from './context';

// Drawn apart from the chart's tree, so it takes the config instead of reading the context.
const {
    payload = {},
    config = {},
    x,
    hideLabel = false,
    hideIndicator = false,
    indicator = 'dot',
    labelKey,
    labelFormatter,
    formatter,
    color,
    class: className,
} = defineProps<{
    payload?: Record<string, unknown>;
    config?: ChartConfig;
    x?: number | Date;
    hideLabel?: boolean;
    hideIndicator?: boolean;
    indicator?: 'line' | 'dot' | 'dashed';
    labelKey?: string;
    labelFormatter?: (x: number | Date) => string;
    formatter?: (value: unknown, key: string) => string;
    color?: string;
    class?: HTMLAttributes['class'];
}>();

const items = computed(() =>
    Object.entries(payload).flatMap(([key, value]) => {
        const item = config[key];
        return item ? [{ key, value, item, color: color ?? item.color ?? `var(--color-${key})` }] : [];
    }),
);
const nestLabel = computed(() => items.value.length === 1 && indicator !== 'dot');
const label = computed(() => {
    if (hideLabel) return undefined;
    if (labelFormatter && x !== undefined) return labelFormatter(x);
    return labelKey ? (config[labelKey]?.label ?? payload[labelKey]) : x;
});

const formatted = (value: unknown, key: string) =>
    formatter?.(value, key) ?? (typeof value === 'number' ? value.toLocaleString() : String(value));
</script>

<template>
    <div
        :class="
            cn(
                'grid min-w-32 items-start gap-1.5 rounded-lg border border-border/50 bg-background px-2.5 py-1.5 text-xs shadow-xl',
                className,
            )
        "
    >
        <div v-if="!nestLabel && label !== undefined" class="font-medium">{{ label }}</div>
        <div class="grid gap-1.5">
            <div
                v-for="entry in items"
                :key="entry.key"
                :class="
                    cn(
                        'flex w-full flex-wrap items-stretch gap-2 [&>svg]:h-2.5 [&>svg]:w-2.5 [&>svg]:text-muted-foreground',
                        indicator === 'dot' && 'items-center',
                    )
                "
            >
                <component :is="entry.item.icon" v-if="entry.item.icon" />
                <div
                    v-else-if="!hideIndicator"
                    :class="
                        cn('shrink-0 rounded-[2px] border-(--color-border) bg-(--color-bg)', {
                            'h-2.5 w-2.5': indicator === 'dot',
                            'w-1': indicator === 'line',
                            'w-0 border-[1.5px] border-dashed bg-transparent': indicator === 'dashed',
                            'my-0.5': nestLabel && indicator === 'dashed',
                        })
                    "
                    :style="{ '--color-bg': entry.color, '--color-border': entry.color }"
                />
                <div :class="cn('flex flex-1 justify-between leading-none', nestLabel ? 'items-end' : 'items-center')">
                    <div class="grid gap-1.5">
                        <div v-if="nestLabel && label !== undefined" class="font-medium">{{ label }}</div>
                        <span class="text-muted-foreground">{{ entry.item.label ?? entry.key }}</span>
                    </div>
                    <span v-if="entry.value != null" class="font-mono font-medium text-foreground tabular-nums">{{
                        formatted(entry.value, entry.key)
                    }}</span>
                </div>
            </div>
        </div>
    </div>
</template>
