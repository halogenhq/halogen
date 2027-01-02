<script setup lang="ts">
import {
    builtinName,
    listOf,
    managerProp,
    recordKey,
    recordUrl,
    type Action,
    type FileDetailsByPath,
    type FileUrls,
    type Form,
    type OptionLabels,
    type RecordView,
    type RelationManagerTable,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { managerHeaderRun, recordActionRun } from '@halogenhq/core/action-items';
import { actionsOf } from '@halogenhq/core/action-run';
import { startingLocale } from '@halogenhq/core/content-locales';
import { recordsTotal } from '@halogenhq/core/table';
import { router, usePage } from '@inertiajs/vue3';
import { computed, onUnmounted, shallowRef, watchPostEffect } from 'vue';
import { useActionRunner, type ActionRunner } from '@/components/actions/action-runner';
import { useResourceActions } from '@/components/actions/header-actions';
import { preload } from '@/components/form/form-chunks';
import { RelationManagerForm } from '@/components/relation-managers/relation-manager-form';
import { DataTable } from '@/components/table/data-table';
import { getJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { toast } from '@/lib/toast';
import ManagerActions from './manager-actions.vue';

// The manager's create, edit or view modal, which takes the slide-over and the width of `action`.
type Opened = {
    action?: Action;
    record?: ResourceRecord;
    optionLabels?: OptionLabels;
    readOnly?: boolean;
    // The read-only form of a record that the manager locks.
    lockedForm?: Form;
    // The related record as its View page shows it, in place of the manager's form.
    view?: RecordView;
    // Of the record's files.
    fileUrls?: FileUrls;
    downloadUrls?: FileUrls;
    fileDetails?: FileDetailsByPath;
    // Until the server answers the record, `record` is the table's row.
    status?: 'loading' | 'failed';
    trigger: HTMLElement | null;
};

const { name, owner, record, table } = defineProps<{
    name: string;
    owner: Resource;
    record: ResourceRecord;
    table: RelationManagerTable;
}>();
defineSlots<{ heading?: () => unknown }>();

const page = usePage();
const panel = usePanel();
const t = useTranslator();
const resource = computed(() => table.resource);
const ownersUrl = computed(() => `${panel.value.path}/${owner.slug}`);
const ownerUrl = computed(() => recordUrl(ownersUrl.value, owner, record));
const url = computed(() => `${ownerUrl.value}/relations/${encodeURIComponent(name)}`);
const prop = computed(() => managerProp(name));
// The translatable columns show the page's content locale, so a switch that leaves the page's props as they are, as the
// edit form's does, reloads the table in it.
const shown = computed(() => startingLocale(resource.value.table.locales, page.url));
watchPostEffect(() => {
    if (shown.value !== null && shown.value !== table.query.locale) router.reload({ only: [prop.value] });
});

const rowRunner = useActionRunner(() => ({ slug: resource.value.slug, resourceUrl: url.value }));
const opened = shallowRef<Opened | null>(null);
const relatedUrl = (related: ResourceRecord) => recordUrl(url.value, resource.value, related);
// Every run reloads the manager's table alone.
const runner: ActionRunner = {
    ...rowRunner,
    run: (action, actionUrl, trigger, options) =>
        rowRunner.run(action, actionUrl, trigger, { ...options, only: [prop.value] }),
};

let reading: AbortController | undefined;
onUnmounted(() => reading?.abort());

// Edit and View open the manager's form at once on the row, and fill it with the record that the manager sends as JSON;
// every other action runs as a record action does, under the related record's URL. The form's controls start loading
// with the click, as its data.
async function open(action: Action, related: ResourceRecord, viewing: boolean, trigger: HTMLElement | null) {
    void preload(resource.value.form.components, viewing ? 'view' : 'edit');
    const opening: Opened = { action, record: related, readOnly: viewing, trigger, status: 'loading' };
    const controller = new AbortController();
    reading = controller;
    opened.value = opening;
    try {
        const answer = await getJson<RecordView | Omit<Opened, 'action' | 'readOnly' | 'status' | 'trigger' | 'view'>>(
            relatedUrl(related),
            {
                params: viewing ? { operation: 'view' } : {},
                signal: controller.signal,
            },
        );
        opened.value = { ...opening, ...('resource' in answer ? { view: answer } : answer), status: undefined };
    } catch {
        if (controller.signal.aborted) return;
        opened.value = { ...opening, status: 'failed' };
        toast({ title: t('relation_managers.failed'), status: 'danger' });
    }
}

const runnerFor = (related: ResourceRecord): ActionRunner => ({
    ...runner,
    run: (action, actionUrl, trigger, options) => {
        const builtin = builtinName(action);
        if (builtin === 'edit' || builtin === 'view') {
            return void open(action, related, builtin === 'view', trigger);
        }
        runner.run(action, actionUrl, trigger, options);
    },
});

const header = computed(() => resource.value.table.headerActions);
const exchange = useResourceActions(resource, () => ({ run: runner.run, running: runner.running.value }), url);

// Attach, Associate and the host's actions run under `{manager}/actions/{name}`, as a list's header actions do under
// the resource's.
function run(action: Action, trigger: HTMLElement | null) {
    const builtin = builtinName(action);
    if (builtin === 'create') return void (opened.value = { action, optionLabels: table.optionLabels, trigger });
    if (builtin === 'export') {
        const total = recordsTotal(table.records, resource.value.table.countLimit);
        return void exchange.exportSelection({ action, count: total ?? undefined });
    }
    exchange.run(action, trigger);
}

// An action of the owner may change anything on its page, which the run reloads whole.
const ownerRunner = useActionRunner(() => ({
    slug: owner.slug,
    resourceUrl: ownersUrl.value,
    uploads: { resource: owner.slug },
}));
const bar = computed(() => {
    const owned = recordActionRun(
        {
            items: header.value,
            states: table.headerActionStates ?? {},
            resource: owner,
            record,
            recordUrl: ownerUrl.value,
            list: listOf(page.url),
            resourceUrl: ownersUrl.value,
            runner: { run: ownerRunner.run, running: ownerRunner.running.value },
        },
        t,
        toast,
    );
    const actions = actionsOf(header.value);
    return managerHeaderRun(actions, owned, { run, running: actions.find(exchange.isRunning)?.name });
});

const embedded = computed(() => ({
    namespace: name,
    prop: prop.value,
    rows: 'action' as const,
    recordUrl: relatedUrl,
    runnerFor,
    url: url.value,
    runner,
    isCard: true,
    actionsAbove: header.value.some((item) => !('group' in item) && builtinName(item) === 'create'),
}));
const actions = computed(() => ({
    items: header.value,
    states: bar.value.states,
    running: bar.value.running,
    modelLabel: resource.value.modelLabel,
    onRun: bar.value.run,
}));

const finalFocus = () => {
    const trigger = opened.value?.trigger;
    return trigger?.isConnected ? trigger : null;
};
function closed() {
    reading?.abort();
    opened.value = null;
}
</script>

<template>
    <DataTable
        :resource="resource"
        :records="table.records"
        :can="table.can"
        :record-actions="table.recordActions"
        :record-urls="table.recordUrls"
        :bulk-actions="table.bulkActions"
        :record-versions="table.recordVersions ?? undefined"
        :query="table.query"
        :filter-forms="table.filterForms"
        :filter-indicators="table.filterIndicators"
        :groups="table.groups"
        :summaries="table.summaries"
        :embedded="embedded"
    >
        <template v-if="$slots.heading" #header>
            <div class="flex flex-wrap items-center gap-x-4 gap-y-3">
                <slot name="heading" />
                <ManagerActions v-if="header.length > 0" v-bind="actions" headed />
            </div>
        </template>
        <template v-if="!$slots.heading && header.length > 0" #actions>
            <ManagerActions v-bind="actions" :headed="false" />
        </template>
    </DataTable>
    <component :is="rowRunner.modal" />
    <component :is="ownerRunner.modal" />
    <component :is="exchange.dialog" />
    <RelationManagerForm
        v-if="opened"
        :key="opened.record ? recordKey(resource, opened.record) : ''"
        :resource="resource"
        :manager-url="url"
        :record="opened.record"
        :option-labels="opened.optionLabels"
        :only="[prop]"
        :action="opened.action"
        :read-only="opened.readOnly"
        :locked-form="opened.lockedForm"
        :view="opened.view"
        :file-urls="opened.fileUrls"
        :download-urls="opened.downloadUrls"
        :file-details="opened.fileDetails"
        :status="opened.status"
        :final-focus="finalFocus"
        @closed="closed"
    />
</template>
