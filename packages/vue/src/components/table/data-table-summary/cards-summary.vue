<script setup lang="ts">
import type { Column, ColumnSummaries } from '@halogenhq/core';
import { computed } from 'vue';
import { cn } from '@/lib/cn';
import { useSummaryTexts } from './summaries';
import SummaryItems from './summary-items.vue';

// Under a list's cards, or a group's, as a table's row of summaries is under its rows.
const { columns, values } = defineProps<{
    columns: Column[];
    // What it sums up: the page's records, all the records, or a group's, which a group's heading above its cards
    // already shows.
    heading: string;
    withoutHeading?: boolean;
    // From edge to edge of the list's card, rather than a box among its boxes.
    isBand?: boolean;
    values: ColumnSummaries | undefined;
}>();
const textsOf = useSummaryTexts();
const sums = computed(() => columns.some((column) => textsOf(column, values).length > 0));
</script>

<template>
    <section
        v-if="sums"
        :aria-label="heading"
        :aria-busy="values ? undefined : true"
        :class="
            cn(
                'flex flex-wrap items-baseline justify-between gap-x-3 gap-y-1 text-sm',
                isBand ? 'border-t px-4 py-3' : 'rounded-md border px-3 py-2',
            )
        "
    >
        <span v-if="!withoutHeading" aria-hidden="true" class="text-muted-foreground">{{ heading }}</span>
        <SummaryItems :columns="columns" :values="values" />
    </section>
</template>
