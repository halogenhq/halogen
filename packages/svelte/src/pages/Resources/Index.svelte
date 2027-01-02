<script module lang="ts">
    import {
        breadcrumbItems,
        builtinName,
        type Resource,
        type ResourcesIndexProps,
        type WithOnceProps,
    } from '@halogenhq/core';
    import { actionsOf } from '@halogenhq/core/action-run';
    import { withHeading } from '@halogenhq/core/heading';
    import ListActions from '@/components/list-actions.svelte';
    import AppLayout from '@/layouts/app-layout.svelte';
    import { lazyPart } from '@/lib/lazy';
    import { chunks } from '@/lib/page-chunks';
    import type { PageLayout } from '@/types';

    type Props = WithOnceProps<ResourcesIndexProps, 'resource'>;

    // A simple resource's create and edit modal.
    const RecordModal = lazyPart(chunks.recordModal, 'RecordModal');

    // The props that a lazily loaded table's page receives after it paints.
    const TABLE_PROPS = ['records', 'can', 'query'];

    // The modal takes the slide-over and the width of the resource's Create or Edit action.
    function modalAction(resource: Resource, name: 'create' | 'edit') {
        const items = name === 'edit' ? resource.table.recordActions : resource.table.headerActions;
        return actionsOf(items).find((action) => builtinName(action) === name);
    }

    export const layout = ({ resource, heading }: Props): PageLayout => {
        // A nested resource's list is a page of its parent record, under the parent's list and record, a resource of a
        // cluster's under the cluster, and a lens under the resource's list.
        const parents = breadcrumbItems(resource.breadcrumbs);
        return [
            AppLayout,
            withHeading(
                {
                    title: resource.navigationLabel,
                    maxContentWidth: resource.maxContentWidth,
                    isWide: true,
                    docksActions: true,
                    breadcrumbs: parents.length ? [...parents, { title: resource.navigationLabel }] : undefined,
                    actions,
                },
                heading,
            ),
        ];
    };
</script>

<script lang="ts">
    import { recordKey, type ResourceRecord, widgetProp } from '@halogenhq/core';
    import { RECORD_MODAL_VISIT, recordModalUrl } from '@halogenhq/core/record-modal';
    import { countsBandChart, LIST_PROPS } from '@halogenhq/core/table';
    import { Deferred, usePage } from '@inertiajs/svelte';
    import { setContext } from 'svelte';
    import RecordsTable from '@/components/records-table.svelte';
    import { RenderHook } from '@/components/render-hook';
    import SubNavigation from '@/components/sub-navigation.svelte';
    import Suspense from '@/components/suspense.svelte';
    import DataTableLoading from '@/components/table/data-table-loading.svelte';
    import { COUNTS_PLACE } from '@/components/table/late-props';
    import ListBand from '@/components/widgets/list-band.svelte';
    import { Widgets } from '@/components/widgets/widget';
    import { useRecordModalStart } from '@/lib/use-record-modal-start.svelte';

    // A simple resource's modal opens from its URL, as `?edit=12`, whose prop the list's links reload alone.
    let {
        resource: schema,
        filters,
        records,
        can,
        recordUrls,
        recordActions,
        bulkActions,
        recordVersions,
        groups,
        boardColumns,
        plannerRows,
        recordParents,
        pageSummaries,
        allSummaries,
        lazyStates,
        query,
        filterForms,
        filterIndicators,
        tabCounts,
        searchCapped,
        savedViews,
        canCreate,
        headerActions,
        actionStates,
        headerWidgets,
        footerWidgets,
        subNavigation,
        simple = false,
        recordModal,
    }: Props = $props();
    const page = usePage();
    useRecordModalStart(() => (simple ? schema.form : undefined));
    // The widgets read the table's query, so each visit that changes it reloads their data with the records.
    const widgetProps = $derived([...headerWidgets, ...footerWidgets].map((widget) => widgetProp(widget.name)));
    const resource = $derived(filters ? { ...schema, table: { ...schema.table, filters } } : schema);
    const editInModal = $derived(
        simple
            ? {
                  url: (record: ResourceRecord) => recordModalUrl(page.url, recordKey(schema, record)),
                  only: RECORD_MODAL_VISIT.only,
              }
            : undefined,
    );
    const band = $derived(countsBandChart(schema.table, headerWidgets));
    const above = $derived(headerWidgets.filter((widget) => widget !== band));
    // The band gives its element, where the table puts its tabs' counts.
    const countsPlace = $state<{ element: HTMLElement | null }>({ element: null });
    setContext(COUNTS_PLACE, countsPlace);
</script>

{#snippet actions()}<ListActions />{/snippet}

{#snippet table()}
    {#if records && can && query}
        <RecordsTable
            {resource}
            {records}
            {can}
            recordUrls={recordUrls ?? undefined}
            recordActions={recordActions ?? undefined}
            bulkActions={bulkActions ?? undefined}
            recordVersions={recordVersions ?? undefined}
            toolbarStates={actionStates}
            {headerActions}
            {query}
            {groups}
            {boardColumns}
            {plannerRows}
            {recordParents}
            {pageSummaries}
            {allSummaries}
            {filterForms}
            {filterIndicators}
            {tabCounts}
            {searchCapped}
            {canCreate}
            {savedViews}
            url={page.url}
            queryProps={widgetProps}
            {lazyStates}
            {editInModal}
        />
    {/if}
{/snippet}

<SubNavigation items={subNavigation}>
    <div class="flex flex-col gap-3 sm:gap-5">
        <RenderHook hook="pageHeaderWidgetsBefore" />
        <Widgets widgets={above} aboveList />
        {#if band}<ListBand widget={band} />{/if}
        <RenderHook hook="pageHeaderWidgetsAfter" />
        <RenderHook hook="listRecordsTableBefore" />
        {#if schema.table.lazyLoaded}
            <Deferred data={TABLE_PROPS} children={table}>
                {#snippet fallback()}<DataTableLoading {resource} />{/snippet}
            </Deferred>
        {:else}
            {@render table()}
        {/if}
        <RenderHook hook="listRecordsTableAfter" />
        <RenderHook hook="pageFooterWidgetsBefore" />
        <Widgets widgets={footerWidgets} />
        <RenderHook hook="pageFooterWidgetsAfter" />
    </div>
    {#if simple && recordModal}
        <Suspense>
            <RecordModal
                resource={schema}
                modal={recordModal}
                action={modalAction(schema, recordModal.record ? 'edit' : 'create')}
                only={[...LIST_PROPS, ...widgetProps]}
            />
        </Suspense>
    {/if}
</SubNavigation>
