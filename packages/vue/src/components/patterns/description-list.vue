<script lang="ts">
export interface DescriptionItem {
    key: string;
    label?: string;
    value?: string;
}
</script>

<script setup lang="ts" generic="Item extends DescriptionItem">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

// Label and value pairs, each stacked, and side by side once the list has the room.
const { items, class: className } = defineProps<{ items: Item[]; class?: HTMLAttributes['class'] }>();
defineSlots<{ label?: (scope: { item: Item }) => unknown; value?: (scope: { item: Item }) => unknown }>();
</script>

<template>
    <div :class="cn('@container min-w-0', className)">
        <dl class="grid gap-4 text-sm">
            <div
                v-for="item in items"
                :key="item.key"
                class="grid min-w-0 gap-1 @md:grid-cols-[minmax(--spacing(32),1fr)_minmax(0,2fr)] @md:gap-4"
            >
                <dt class="text-muted-foreground">
                    <slot name="label" :item="item">{{ item.label }}</slot>
                </dt>
                <dd class="min-w-0 wrap-anywhere">
                    <slot name="value" :item="item">{{ item.value }}</slot>
                </dd>
            </div>
        </dl>
    </div>
</template>
