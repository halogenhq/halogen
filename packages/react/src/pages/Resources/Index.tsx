import {
    breadcrumbItems,
    builtinName,
    recordKey,
    type Form,
    type ResourceRecord,
    type ResourcesIndexProps,
    type WithOnceProps,
} from '@halogenhq/core';
import { actionsOf } from '@halogenhq/core/action-run';
import { withHeading } from '@halogenhq/core/heading';
import { RECORD_MODAL_VISIT, recordModalUrl } from '@halogenhq/core/record-modal';
import {
    awaitingLazyStates,
    LAZY,
    countsBandChart,
    LIST_PROPS,
    withAskedLazyStates,
    withLazyStates,
    type LazyStateRows,
} from '@halogenhq/core/table';
import { Deferred, Link, router, usePage, WhenVisible } from '@inertiajs/react';
import { PlusIcon } from 'lucide-react';
import { memo, useEffect, useMemo, useState, type ComponentProps } from 'react';
import { Suspense } from '@/components/suspense';
import { ResourceHeaderActions } from '@/components/actions/header-actions';
import { CreateLink } from '@/components/create-link';
import { DataTable } from '@/components/table/data-table';
import { DataTableLoading } from '@/components/table/data-table-loading';
import { RenderHook } from '@/components/render-hook';
import { CountsSlotContext } from '@/components/table/late-props';
import { SubNavigation } from '@/components/sub-navigation';
import { Widgets, widgetProp } from '@/components/widgets/widget';
import { Button } from '@/components/patterns/button';
import { useSlot } from '@/hooks/use-slot';
import { useAllSummaries } from '@/hooks/use-all-summaries';
import AppLayout from '@/layouts/app-layout';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { chunks, startRecordModal } from '@/lib/page-chunks';
import { usePanel } from '@/lib/panel-context';
import type { PageLayout } from '@/types';

type Props = WithOnceProps<ResourcesIndexProps, 'resource'>;

// A simple resource's create and edit modal.
const ListBand = lazyExport(() => import('@/components/widgets/list-band'), 'ListBand');
const RecordModal = lazyExport(chunks.recordModal, 'RecordModal');

// The props that a lazily loaded table's page receives after it paints.
const TABLE_PROPS = ['records', 'can', 'query'];

// A simple resource's modal opens from its URL, as `?edit=12`, whose prop the list's links reload alone.
export default function Index({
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
}: Props) {
    const { url } = usePage();
    useRecordModalStart(simple ? schema.form : undefined);
    // The widgets read the table's query, so each visit that changes it reloads their data with the records.
    const widgetProps = useMemo(
        () => [...headerWidgets, ...footerWidgets].map((widget) => widgetProp(widget.name)),
        [headerWidgets, footerWidgets],
    );
    const resource = useMemo(
        () => (filters ? { ...schema, table: { ...schema.table, filters } } : schema),
        [schema, filters],
    );
    const editInModal = useMemo(
        () =>
            simple
                ? {
                      url: (record: ResourceRecord) => recordModalUrl(url, recordKey(schema, record)),
                      only: RECORD_MODAL_VISIT.only,
                  }
                : undefined,
        [simple, url, schema],
    );
    const counts = useSlot();
    const band = countsBandChart(schema.table, headerWidgets);
    const above = useMemo(() => headerWidgets.filter((widget) => widget !== band), [headerWidgets, band]);
    const saved = [...LIST_PROPS, ...widgetProps];
    const table = records && can && query && (
        <RecordsTable
            resource={resource}
            records={records}
            can={can}
            recordUrls={recordUrls ?? undefined}
            recordActions={recordActions ?? undefined}
            bulkActions={bulkActions ?? undefined}
            recordVersions={recordVersions ?? undefined}
            toolbarStates={actionStates}
            headerActions={headerActions}
            query={query}
            groups={groups}
            boardColumns={boardColumns}
            pageSummaries={pageSummaries}
            allSummaries={allSummaries}
            filterForms={filterForms}
            filterIndicators={filterIndicators}
            tabCounts={tabCounts}
            searchCapped={searchCapped}
            canCreate={canCreate}
            savedViews={savedViews}
            url={url}
            queryProps={widgetProps}
            lazyStates={lazyStates}
            editInModal={editInModal}
        />
    );
    return (
        <SubNavigation items={subNavigation}>
            <div className="flex flex-col gap-3 sm:gap-5">
                <RenderHook hook="pageHeaderWidgetsBefore" />
                <Widgets widgets={above} aboveList />
                {band && (
                    <Suspense>
                        <ListBand widget={band} counts={counts} />
                    </Suspense>
                )}
                <RenderHook hook="pageHeaderWidgetsAfter" />
                <RenderHook hook="listRecordsTableBefore" />
                <CountsSlotContext value={band ? counts : null}>
                    {schema.table.lazyLoaded ? (
                        <Deferred data={TABLE_PROPS} fallback={<DataTableLoading resource={resource} />}>
                            {table}
                        </Deferred>
                    ) : (
                        table
                    )}
                </CountsSlotContext>
                <RenderHook hook="listRecordsTableAfter" />
                <RenderHook hook="pageFooterWidgetsBefore" />
                <Widgets widgets={footerWidgets} />
                <RenderHook hook="pageFooterWidgetsAfter" />
            </div>
            {simple && recordModal && (
                <Suspense>
                    <RecordModal
                        resource={schema}
                        modal={recordModal}
                        action={modalAction(schema, recordModal.record ? 'edit' : 'create')}
                        only={saved}
                    />
                </Suspense>
            )}
        </SubNavigation>
    );
}

// The modal's code starts with the visit that asks for its data (`recordModalUrl`), rather than once the data arrives.
function useRecordModalStart(form?: Form) {
    useEffect(() => {
        if (!form) return;
        return router.on('start', ({ detail: { visit } }) => {
            const { searchParams } = visit.url;
            if (searchParams.has('create')) startRecordModal(form, 'create');
            else if (searchParams.has('edit')) startRecordModal(form, 'edit');
        });
    }, [form]);
}

type RecordsTableProps = Omit<ComponentProps<typeof DataTable>, 'summaries'> &
    Pick<Props, 'lazyStates' | 'pageSummaries' | 'allSummaries'>;

// The lazy columns' values arrive after the rows, asked for by the route keys of the rows that wait for them.
function RecordsTable({ lazyStates, pageSummaries, allSummaries, ...props }: RecordsTableProps) {
    const { resource, records, query } = props;
    const routeKey = resource.recordRouteKeyName;
    const all = useAllSummaries(allSummaries, query);
    // A source that pages its own rows sums up the page's alone.
    const summaries = useMemo(
        () => (all !== null || pageSummaries ? { page: pageSummaries, all } : null),
        [pageSummaries, all],
    );
    const [asked, setAsked] = useState<LazyStateRows>(NO_ROWS);
    const rows = useMemo(
        () => withLazyStates(records, lazyStates, routeKey, asked),
        [records, lazyStates, routeKey, asked],
    );
    // A page that answers `null` has no lazy column to ask about. One request asks for a page's worth of rows, which
    // the server reads at once.
    const awaiting =
        lazyStates === null
            ? []
            : awaitingLazyStates(resource.table.columns, rows.data, routeKey).slice(0, records.per_page);
    return (
        <div className="relative">
            {awaiting.length > 0 && (
                <LazyStatesLoader
                    key={awaiting.join(' ')}
                    keys={awaiting}
                    onLoaded={() =>
                        setAsked((current) => withAskedLazyStates(current, records.data, awaiting, routeKey))
                    }
                />
            )}
            <DataTable {...props} records={rows} summaries={summaries} />
        </div>
    );
}

const NO_ROWS: LazyStateRows = new Map();

function LazyStatesLoader({ keys, onLoaded }: { keys: string[]; onLoaded: () => void }) {
    return (
        <div aria-hidden className="pointer-events-none absolute inset-0 *:h-full">
            <WhenVisible
                data="lazyStates"
                params={{ data: { [LAZY]: keys }, preserveUrl: true, onSuccess: onLoaded }}
                always
                fallback={null}
            >
                {null}
            </WhenVisible>
        </div>
    );
}

// The modal takes the slide-over and the width of the resource's Create or Edit action.
function modalAction(resource: Props['resource'], name: 'create' | 'edit') {
    const items = name === 'edit' ? resource.table.recordActions : resource.table.headerActions;
    return actionsOf(items).find((action) => builtinName(action) === name);
}

function CreateInModal({ label }: { label: string }) {
    const { url } = usePage();
    return (
        <Button size="lg" render={<Link href={recordModalUrl(url, null)} {...RECORD_MODAL_VISIT} />}>
            <PlusIcon data-icon="inline-start" />
            {label}
        </Button>
    );
}

type PageActionsProps = Pick<Props, 'resource' | 'headerActions' | 'actionStates' | 'canCreate' | 'simple'>;

// Inertia builds the layout's props with each answer, so a memo keeps the actions as they are until their own change.
const PageActions = memo(function PageActions({
    resource,
    headerActions,
    actionStates,
    canCreate,
    simple,
}: PageActionsProps) {
    const t = useTranslator();
    const panel = usePanel();
    const label = t('resources.actions.new', { label: resource.modelLabel });
    return (
        <ResourceHeaderActions
            resource={resource}
            actions={headerActions}
            states={actionStates}
            deepLinks
            primary={
                canCreate &&
                (simple ? (
                    <CreateInModal label={label} />
                ) : (
                    <Button size="lg" render={<CreateLink href={`${panel.path}/${resource.slug}/create`} />}>
                        <PlusIcon data-icon="inline-start" />
                        {label}
                    </Button>
                ))
            }
        />
    );
});

Index.layout = ({ resource, headerActions, actionStates, canCreate, simple, heading }: Props): PageLayout => {
    // A nested resource's list is a page of its parent record, under the parent's list and record, a resource of a
    // cluster's under the cluster, and a lens under the resource's list.
    const parents = breadcrumbItems(resource.breadcrumbs);
    return [
        AppLayout,
        withHeading(
            {
                title: resource.navigationLabel,
                maxContentWidth: resource.maxContentWidth,
                docksActions: true,
                breadcrumbs: parents.length ? [...parents, { title: resource.navigationLabel }] : undefined,
                actions: (
                    <PageActions
                        resource={resource}
                        headerActions={headerActions}
                        actionStates={actionStates}
                        canCreate={canCreate}
                        simple={simple}
                    />
                ),
            },
            heading,
        ),
    ];
};
