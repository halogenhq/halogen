<script setup lang="ts">
import { recordUrl, type ResourceRecord, type TableWidgetData } from '@halogenhq/core';
import { widgetListUrl } from '@halogenhq/core/table';
import { Link, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import { useActionRunner } from '@/components/actions/action-runner';
import { Button } from '@/components/patterns/button';
import { RenderHook } from '@/components/render-hook';
import { DataTable } from '@/components/table/data-table';
import { useTranslator } from '@/lib/i18n';

// The table's state lives under the widget's `name` in the page's query string, as `latest-posts[page]=2`, and its
// visits reload the widget's prop alone.
const { data, name, prop, heading, description } = defineProps<{
    data: TableWidgetData;
    name: string;
    prop: string;
    // In the place of the table's own.
    heading?: string | null;
    description?: string | null;
}>();

const t = useTranslator();
const page = usePage();
const resource = computed(() =>
    heading
        ? {
              ...data.resource,
              table: { ...data.resource.table, heading, description: description ?? undefined },
          }
        : data.resource,
);
const base = computed(() => `${page.props.panel.path}/${resource.value.slug}`);
// The record actions run under the resource's URL, as they would on its list, and open their modals here. A run reloads
// the widget and the navigation's badges alone, rather than every widget.
const runner = useActionRunner(() => ({
    slug: resource.value.slug,
    resourceUrl: base.value,
    defaults: { only: [prop, 'navigationBadges'] },
}));
const embedded = computed(() => ({
    namespace: name,
    prop,
    isCard: true,
    withoutPagination: !data.paginated,
    rows: 'page' as const,
    recordUrl: (record: ResourceRecord) => recordUrl(base.value, resource.value, record),
    runnerFor: () => runner,
    url: base.value,
    runner,
}));
const list = computed(() => widgetListUrl(data));
</script>

<template>
    <div class="flex flex-col gap-3 md:gap-5">
        <RenderHook hook="tableWidgetStart" />
        <DataTable
            :resource="resource"
            :records="data.records"
            :can="data.can"
            :record-actions="data.recordActions"
            :record-urls="data.recordUrls"
            :query="data.query"
            :planner-rows="data.plannerRows"
            :summaries="data.summaries"
            :embedded="embedded"
        >
            <template v-if="list" #headingEnd>
                <Button variant="ghost" size="sm" class="-my-1 -me-2.75">
                    <template #render="{ props, children }">
                        <Link v-bind="props" :href="list"><component :is="children" /></Link>
                    </template>
                    {{ t('screens.open_list') }}
                </Button>
            </template>
        </DataTable>
        <RenderHook hook="tableWidgetEnd" />
        <component :is="runner.modal" />
    </div>
</template>
