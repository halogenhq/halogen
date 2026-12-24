<script setup lang="ts">
import {
    isBuiltin,
    placement,
    shownComponents,
    type ColumnSpan,
    type Component,
    type Operation,
} from '@halogenhq/core';
import { gridItem, type PerSize } from '@halogenhq/core/grid';
import { computed } from 'vue';
import { GridLayout } from '@/components/fields/grid';
import { cn } from '@/lib/cn';
import FormSkeletonItem from './form-skeleton-item.vue';

const { components, operation, columns, fallback } = defineProps<{
    components: Component[];
    operation: Operation;
    columns: PerSize<number>;
    fallback: ColumnSpan;
}>();
const cells = computed(() =>
    shownComponents(components, operation)
        .filter(
            (component) =>
                !('visibleWhen' in component || 'hiddenWhen' in component || component.component === 'Hidden'),
        )
        .map((component) => ({
            component,
            ...gridItem(columns, isBuiltin(component) ? placement(component) : component, fallback),
        })),
);
</script>

<template>
    <GridLayout :columns="columns">
        <div
            v-for="({ component, className, style }, index) in cells"
            :key="index"
            :class="cn('min-w-0', className)"
            :style="style"
        >
            <FormSkeletonItem :component="component" :operation="operation" :columns="columns">
                <template #fields="layout">
                    <FormSkeletonFields :operation="operation" v-bind="layout" />
                </template>
            </FormSkeletonItem>
        </div>
    </GridLayout>
</template>
