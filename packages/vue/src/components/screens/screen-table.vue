<script lang="ts">
import type { Records } from '@halogenhq/core';
import { computed, onMounted, onUnmounted, ref, useTemplateRef } from 'vue';
import type { ActionRunner } from '@/components/actions/action-runner';

// In an answer narrower than this, whose panel the user sizes, a record is a line rather than a table's row.
const TABLE_FROM = 480;

const NO_RUNNER: ActionRunner = { run: () => {}, running: computed(() => null), modal: () => null };

const hasOnePage = (records: Records) => 'last_page' in records && records.last_page <= 1;

function useNarrow(measured: () => HTMLElement | null) {
    const isNarrow = ref(true);
    let observer: ResizeObserver | undefined;
    onMounted(() => {
        const element = measured()!;
        const measure = () => (isNarrow.value = element.clientWidth < TABLE_FROM);
        measure();
        observer = new ResizeObserver(measure);
        observer.observe(element);
    });
    onUnmounted(() => observer?.disconnect());
    return isNarrow;
}
</script>

<script setup lang="ts">
import { listUrl as listAddress, recordUrl, type ResourceRecord, type TableWidgetData } from '@halogenhq/core';
import { tableRange } from '@halogenhq/core/screens';
import type { ListParams } from '@halogenhq/core/table';
import { Link } from '@inertiajs/vue3';
import { Button } from '@/components/patterns/button';
import type { EmbeddedTable } from '@/components/table/data-table-props';
import { DataTable } from '@/components/table/data-table';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

// A screen's table pages, sorts, searches and filters in place, on no page's props, and its rows open their records.
// Its actions stay on the list, which **Open the list** leads to with the same query.
const { data, heading, listUrl, namespace, source, inAnswer } = defineProps<{
    data: TableWidgetData;
    heading?: string;
    // The resource's list with the table's query.
    listUrl?: string;
    namespace: string;
    source: { visit: (params: ListParams) => void; loading: boolean };
    // In an answer, whose panel leaves it its rows, its sort and its pages. The search, the filters, View and **Open
    // the list** are on the screen's page.
    inAnswer: boolean;
}>();

const t = useTranslator();
const panel = usePanel();
// The part's query names its tab, so the list's tabs, which would show All over a filtered part, stay on the list.
const resource = computed(() => ({
    ...data.resource,
    table: { ...data.resource.table, tabs: undefined, ...(heading ? { heading, description: undefined } : {}) },
}));
const root = useTemplateRef('root');
const isNarrow = useNarrow(() => root.value);
const base = computed(() => `${panel.value.path}/${resource.value.slug}`);
const embedded = computed((): EmbeddedTable => ({
    namespace,
    prop: '',
    withoutPagination: !data.paginated || hasOnePage(data.records),
    withoutToolbar: inAnswer,
    isCard: !inAnswer,
    isOnCard: inAnswer,
    isNarrow: inAnswer && isNarrow.value,
    rows: 'page',
    recordUrl: (record: ResourceRecord) => recordUrl(base.value, resource.value, record),
    runnerFor: () => NO_RUNNER,
    url: listAddress(panel.value.path, resource.value),
    runner: NO_RUNNER,
    source,
    // An answer's parts sit under its screen's title, as the other parts' headings do.
    headingLevel: inAnswer ? 'h5' : 'h2',
}));
</script>

<template>
    <div ref="root">
        <DataTable
            :resource="resource"
            :records="data.records"
            :can="data.can"
            :record-urls="data.recordUrls"
            :query="data.query"
            :summaries="data.summaries"
            :embedded="embedded"
        >
            <!-- What an answer without a pager shows of its records is beside its heading. -->
            <template v-if="inAnswer && resource.table.heading && !data.paginated" #headingEnd>
                <p class="shrink-0 text-sm text-muted-foreground tabular-nums">{{ tableRange(data, t) }}</p>
            </template>
            <template v-else-if="listUrl && !inAnswer" #headingEnd>
                <Button variant="ghost" size="sm" class="-my-1 -me-2.75">
                    <template #render="{ props, children }">
                        <Link v-bind="props" :href="listUrl"><component :is="children" /></Link>
                    </template>
                    {{ t('screens.open_list') }}
                </Button>
            </template>
        </DataTable>
    </div>
</template>
