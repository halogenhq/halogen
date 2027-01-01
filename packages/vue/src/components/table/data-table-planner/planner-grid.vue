<script setup lang="ts">
import { createPlannerGrid, type PlannerGrid, type PlannerGridOptions } from '@halogenhq/core/planner';
import type { RowState } from '@halogenhq/core/table';
import { onBeforeUnmount, onMounted, ref, useTemplateRef, watchPostEffect } from 'vue';
import { drawPlanner } from './draw-planner';

// The grid draws in the browser alone, so the names of the rows hold its place until it has.
const { options } = defineProps<{ options: PlannerGridOptions<RowState> }>();
const target = useTemplateRef<HTMLElement>('target');
const isDrawn = ref(false);
let grid: PlannerGrid<RowState> | undefined;

onMounted(() => {
    grid = createPlannerGrid(target.value!, drawPlanner, options);
    isDrawn.value = true;
});
watchPostEffect(() => {
    const next = options;
    grid?.setOptions(next);
});
onBeforeUnmount(() => grid?.destroy());
</script>

<template>
    <div ref="target" />
    <ul v-if="!isDrawn" class="divide-y pt-9">
        <li
            v-for="{ key, label } in options.lanes"
            :key="key"
            class="flex h-14 items-center truncate px-4 text-sm font-medium"
        >
            {{ label }}
        </li>
    </ul>
</template>
