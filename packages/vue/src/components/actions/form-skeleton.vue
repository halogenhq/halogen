<script setup lang="ts">
import type { Component, Operation, ResponsiveCount } from '@halogenhq/core';
import { gridColumns } from '@halogenhq/core/grid';
import FormSkeletonFields from './form-skeleton-fields.vue';

// The form or the infolist of a modal whose record is on its way: its labels, over the room that each value takes, so
// that the modal hardly changes its height as the record arrives. What a condition shows waits for the record.
const {
    components,
    operation,
    columns = {},
} = defineProps<{ components: Component[]; operation: Operation; columns?: ResponsiveCount }>();
</script>

<template>
    <div aria-hidden="true">
        <FormSkeletonFields
            :components="components"
            :operation="operation"
            :columns="gridColumns(columns)"
            fallback="full"
        />
    </div>
</template>
