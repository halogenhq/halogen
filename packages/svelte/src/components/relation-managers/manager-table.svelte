<script lang="ts">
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
    import { router, usePage } from '@inertiajs/svelte';
    import { onDestroy, untrack, type Snippet } from 'svelte';
    import { ActionRunnerModal, useActionRunner, type RunnerState } from '@/components/actions/action-runner';
    import { ResourceDialogs, useResourceActions } from '@/components/actions/header-actions';
    import { preload } from '@/components/form/form-chunks';
    import RelationManagerForm from '@/components/relation-managers/relation-manager-form/form-modal.svelte';
    import DataTable from '@/components/table/data-table.svelte';
    import { getJson } from '@/lib/http.svelte';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { toast } from '@/lib/toast';
    import ManagerActions from './manager-actions.svelte';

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

    let {
        name,
        owner,
        record,
        table,
        heading,
    }: {
        name: string;
        owner: Resource;
        record: ResourceRecord;
        table: RelationManagerTable;
        heading?: Snippet;
    } = $props();

    const page = usePage();
    const panel = usePanel();
    const t = useTranslator();
    const resource = $derived(table.resource);
    const ownersUrl = $derived(`${panel.current.path}/${owner.slug}`);
    const ownerUrl = $derived(recordUrl(ownersUrl, owner, record));
    const url = $derived(`${ownerUrl}/relations/${encodeURIComponent(name)}`);
    const prop = $derived(managerProp(name));
    // The translatable columns show the page's content locale, so a switch that leaves the page's props as they are, as the
    // edit form's does, reloads the table in it.
    const shown = $derived(startingLocale(resource.table.locales, page.url));
    $effect(() => {
        if (shown === null || shown === table.query.locale) return;
        untrack(() => router.reload({ only: [prop] }));
    });

    const rowRunner = useActionRunner(() => ({ slug: resource.slug, resourceUrl: url }));
    let opened = $state.raw<Opened | null>(null);
    const relatedUrl = (related: ResourceRecord) => recordUrl(url, resource, related);
    // Every run reloads the manager's table alone.
    const runner: RunnerState = {
        get running() {
            return rowRunner.running;
        },
        run: (action, actionUrl, trigger, options) =>
            rowRunner.run(action, actionUrl, trigger, { ...options, only: [prop] }),
    };

    let reading: AbortController | undefined;
    onDestroy(() => reading?.abort());

    // Edit and View open the manager's form at once on the row, and fill it with the record that the manager sends as JSON;
    // every other action runs as a record action does, under the related record's URL. The form's controls start loading
    // with the click, as its data.
    async function open(action: Action, related: ResourceRecord, viewing: boolean, trigger: HTMLElement | null) {
        void preload(resource.form.components, viewing ? 'view' : 'edit');
        const opening: Opened = { action, record: related, readOnly: viewing, trigger, status: 'loading' };
        const controller = new AbortController();
        reading = controller;
        opened = opening;
        try {
            const answer = await getJson<
                RecordView | Omit<Opened, 'action' | 'readOnly' | 'status' | 'trigger' | 'view'>
            >(relatedUrl(related), {
                params: viewing ? { operation: 'view' } : {},
                signal: controller.signal,
            });
            opened = { ...opening, ...('resource' in answer ? { view: answer } : answer), status: undefined };
        } catch {
            if (controller.signal.aborted) return;
            opened = { ...opening, status: 'failed' };
            toast({ title: t('relation_managers.failed'), status: 'danger' });
        }
    }

    const runnerFor = (related: ResourceRecord): RunnerState => ({
        get running() {
            return runner.running;
        },
        run: (action, actionUrl, trigger, options) => {
            const builtin = builtinName(action);
            if (builtin === 'edit' || builtin === 'view') {
                return void open(action, related, builtin === 'view', trigger);
            }
            runner.run(action, actionUrl, trigger, options);
        },
    });

    const header = $derived(resource.table.headerActions);
    const exchange = useResourceActions(() => ({ resource, runner, url }));

    // Attach, Associate and the host's actions run under `{manager}/actions/{name}`, as a list's header actions do under
    // the resource's.
    function run(action: Action, trigger: HTMLElement | null) {
        const builtin = builtinName(action);
        if (builtin === 'create') return void (opened = { action, optionLabels: table.optionLabels, trigger });
        if (builtin === 'export') {
            const total = recordsTotal(table.records, resource.table.countLimit);
            return void exchange.exportSelection({ action, count: total ?? undefined });
        }
        exchange.run(action, trigger);
    }

    // An action of the owner may change anything on its page, which the run reloads whole.
    const ownerRunner = useActionRunner(() => ({
        slug: owner.slug,
        resourceUrl: ownersUrl,
        uploads: { resource: owner.slug },
    }));
    const owned = $derived(
        recordActionRun(
            {
                items: header,
                states: table.headerActionStates ?? {},
                resource: owner,
                record,
                recordUrl: ownerUrl,
                list: listOf(page.url),
                resourceUrl: ownersUrl,
                runner: ownerRunner,
            },
            t,
            toast,
        ),
    );
    const bar = $derived(
        managerHeaderRun(actionsOf(header), owned, { run, running: actionsOf(header).find(exchange.isRunning)?.name }),
    );

    const embedded = $derived({
        namespace: name,
        prop,
        rows: 'action' as const,
        recordUrl: relatedUrl,
        runnerFor,
        url,
        runner,
        isCard: true,
        actionsAbove: header.some((item) => !('group' in item) && builtinName(item) === 'create'),
    });
    const actions = $derived({
        items: header,
        states: bar.states,
        running: bar.running,
        modelLabel: resource.modelLabel,
        onRun: bar.run,
    });

    const finalFocus = () => {
        const trigger = opened?.trigger;
        return trigger?.isConnected ? trigger : null;
    };
    function closed() {
        reading?.abort();
        opened = null;
    }
</script>

{#snippet headed()}
    <div class="flex flex-wrap items-center gap-x-4 gap-y-3">
        {@render heading?.()}
        {#if header.length > 0}<ManagerActions {...actions} headed />{/if}
    </div>
{/snippet}

{#snippet toolbar()}<ManagerActions {...actions} headed={false} />{/snippet}

<DataTable
    {resource}
    records={table.records}
    can={table.can}
    recordActions={table.recordActions}
    recordUrls={table.recordUrls}
    bulkActions={table.bulkActions}
    recordVersions={table.recordVersions ?? undefined}
    query={table.query}
    filterForms={table.filterForms}
    filterIndicators={table.filterIndicators}
    groups={table.groups}
    summaries={table.summaries}
    {embedded}
    header={heading ? headed : undefined}
    actions={!heading && header.length > 0 ? toolbar : undefined}
/>
<ActionRunnerModal runner={rowRunner} />
<ActionRunnerModal runner={ownerRunner} />
<ResourceDialogs actions={exchange} />
{#if opened}
    <RelationManagerForm
        {resource}
        managerUrl={url}
        record={opened.record}
        optionLabels={opened.optionLabels}
        only={[prop]}
        action={opened.action}
        readOnly={opened.readOnly}
        lockedForm={opened.lockedForm}
        view={opened.view}
        fileUrls={opened.fileUrls}
        downloadUrls={opened.downloadUrls}
        fileDetails={opened.fileDetails}
        status={opened.status}
        {finalFocus}
        onClosed={closed}
    />
{/if}
