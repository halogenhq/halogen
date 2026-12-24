<script setup lang="ts">
import type { Column, ColumnSummaries } from '@halogenhq/core';
import SummaryItems from './summary-items.vue';

// At the end of a group's heading, for a group that is collapsed or sums up a single column.
defineProps<{ columns: Column[]; values: ColumnSummaries }>();
</script>

<template>
    <SummaryItems :columns="columns" :values="values" />
</template>
