<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// The rows of summaries load with the first list whose columns summarize their values.
const DataTableSummary = lazyPart(() => import('@/components/table/data-table-summary/data-table-summary.vue'));
</script>

<script setup lang="ts">
import type { Column } from '@halogenhq/core';
import { inject } from 'vue';
import PartSuspense from '@/components/suspense.vue';
import type { SummaryCell } from '@/components/table/data-table-summary/summaries';
import { SUMMARIES } from '@/components/table/late-props';

defineProps<{ cells: SummaryCell[]; schemaColumns: Map<string, Column>; label: string }>();
const summaries = inject(SUMMARIES, () => undefined);
</script>

<template>
    <PartSuspense v-if="summaries()">
        <DataTableSummary :cells="cells" :schema-columns="schemaColumns" :label="label" :summaries="summaries()!" />
        <template #failed />
    </PartSuspense>
</template>
