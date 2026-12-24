<script setup lang="ts">
import { tracks, type PerSize } from '@halogenhq/core/grid';
import { computed, type HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

defineOptions({ inheritAttrs: false });

// The grid is its own container, so that the same grid in a modal and on a page each lay out by the width they have. A
// grid that `fits` its content, as a table's cell holds, is none: a container's width ignores its content, and the
// table would squeeze the cell to nothing.
const {
    columns,
    fits = false,
    class: className,
} = defineProps<{ columns: PerSize<number>; fits?: boolean; class?: HTMLAttributes['class'] }>();
const layout = computed(() => tracks(columns, fits));
const classes = 'empty-lists-parted grid gap-x-4 gap-y-5 max-sm:has-[>*>*>[data-halogen-card]]:gap-y-3';
</script>

<template>
    <div data-slot="grid-container" :class="cn(!fits && '@container')">
        <div data-slot="grid" v-bind="$attrs" :class="cn(classes, layout.className, className)" :style="layout.style">
            <slot />
        </div>
    </div>
</template>
