<script setup lang="ts">
import type { ResourceRecord, SparklineColumn } from '@halogenhq/core';
import { awaitsLazyState } from '@halogenhq/core/table';
import { LazyPlaceholder } from '@/components/columns/placeholder';
import SparklineFigure from './sparkline-figure.vue';

const { column, value, record } = defineProps<{ column: SparklineColumn; value: unknown; record: ResourceRecord }>();
</script>

<template>
    <LazyPlaceholder v-if="awaitsLazyState(column, record)" :label="column.label" />
    <SparklineFigure v-else :value="value" :color="column.color" :placeholder="column.placeholder" class="h-5 w-24" />
</template>
