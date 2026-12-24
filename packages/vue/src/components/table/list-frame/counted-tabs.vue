<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// A list's tabs load with the first list that has them.
const DataTableTabs = lazyPart(() => import('@/components/table/data-table-tabs.vue'));
</script>

<script setup lang="ts">
import type { TableTab } from '@halogenhq/core';
import { inject } from 'vue';
import { TAB_COUNTS } from '@/components/table/late-props';

defineProps<{
    tabs: TableTab[];
    active: string | undefined;
    countLimit?: number | null;
    label: string;
    withoutCounts: boolean;
}>();
const counts = inject(TAB_COUNTS, () => undefined);
</script>

<template>
    <DataTableTabs
        :tabs="tabs"
        :active="active"
        :count-limit="countLimit"
        :label="label"
        :counts="withoutCounts ? undefined : (counts() ?? undefined)"
    />
</template>
