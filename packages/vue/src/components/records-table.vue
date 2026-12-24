<script setup lang="ts">
import type { ResourcesIndexProps } from '@halogenhq/core';
import { awaitingLazyStates, withAskedLazyStates, withLazyStates, type LazyStateRows } from '@halogenhq/core/table';
import { computed, shallowRef } from 'vue';
import LazyStatesLoader from '@/components/lazy-states-loader.vue';
import { DataTable } from '@/components/table/data-table';
import type { ListProps } from '@/components/table/data-table-props';
import { useAllSummaries } from '@/lib/use-all-summaries';

// The lazy columns' values arrive after the rows, asked for by the route keys of the rows that wait for them.
const { lazyStates, pageSummaries, allSummaries, records, ...list } = defineProps<
    ListProps & Pick<ResourcesIndexProps, 'lazyStates' | 'pageSummaries' | 'allSummaries' | 'tabCounts'>
>();
const routeKey = computed(() => list.resource.recordRouteKeyName);
const all = useAllSummaries(() => ({ values: allSummaries, query: list.query }));
// A source that pages its own rows sums up the page's alone.
const summaries = computed(() =>
    all.value !== null || pageSummaries ? { page: pageSummaries, all: all.value } : null,
);
const asked = shallowRef<LazyStateRows>(new Map());
const rows = computed(() => withLazyStates(records, lazyStates, routeKey.value, asked.value));
// A page that answers `null` has no lazy column to ask about. One request asks for a page's worth of rows, which the
// server reads at once.
const awaiting = computed(() =>
    lazyStates === null
        ? []
        : awaitingLazyStates(list.resource.table.columns, rows.value.data, routeKey.value).slice(0, records.per_page),
);

function answered(keys: string[]) {
    asked.value = withAskedLazyStates(asked.value, records.data, keys, routeKey.value);
}
</script>

<template>
    <div class="relative">
        <LazyStatesLoader v-if="awaiting.length > 0" :key="awaiting.join(' ')" :keys="awaiting" @loaded="answered" />
        <DataTable v-bind="list" :records="rows" :summaries="summaries" />
    </div>
</template>
