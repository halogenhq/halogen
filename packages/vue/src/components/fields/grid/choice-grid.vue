<script setup lang="ts">
import type { GridDirection } from '@halogenhq/core';
import { choiceLayout, type PerSize } from '@halogenhq/core/grid';
import { computed, type HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

defineOptions({ inheritAttrs: false });

const {
    columns,
    direction,
    class: className,
} = defineProps<{
    columns: PerSize<number>;
    direction?: GridDirection | null;
    class?: HTMLAttributes['class'];
}>();
const layout = computed(() => choiceLayout(columns, direction));
</script>

<template>
    <div data-slot="grid-container" class="@container">
        <div data-slot="grid" v-bind="$attrs" :class="cn(layout.className, className)" :style="layout.style">
            <slot />
        </div>
    </div>
</template>
