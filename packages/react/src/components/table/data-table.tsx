import {
    listUrl,
    type ActionGroup,
    type ActionItem,
    type BulkActionNames,
    type FilterIndicator,
    type RecordAbilities,
    type RecordActionState,
    type RecordActionStates,
    type RecordGroup,
    type Records,
    type RecordUrls,
    type RecordVersions,
    type Resource,
    type ResourceRecord,
    type SavedViews,
    type TableQuery,
} from '@halogenhq/core';
import { actionsOf } from '@halogenhq/core/action-run';
import {
    listsTableOrder,
    opensDefaultView,
    RECORD_PROPS,
    shownTab,
    type HeldSelection,
    type ListParams,
} from '@halogenhq/core/table';
import { besideFrom, sidebarSide } from '@halogenhq/core/filters';
import { memo, useRef, useState, type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import { SharedMenus, type MenuTarget } from '@/components/actions/action-group-menu';
import { useActionRunner, type ActionRunner } from '@/components/actions/action-runner';
import { ViewModal } from '@/components/actions/view-modal';
import { RecordsContext } from '@/components/columns/text-column';
import { SharedTips } from '@/components/patterns/tip';
import { RowsContext } from '@/components/table/data-table-cells';
import { DataTableGrid, SKELETON_ROWS } from '@/components/table/data-table-grid';
import { DataTablePagination } from '@/components/table/data-table-pagination';
import { DataTableScroll } from '@/components/table/data-table-scroll';
import type { FooterSummaries } from '@/components/table/data-table-summary';
import { SummariesContext, TabCountsContext } from '@/components/table/late-props';
import { CardsLoading, ListCards } from '@/components/table/list-cards';
import { ListFrame, type HeadingLevel } from '@/components/table/list-frame';
import { ListToolbar } from '@/components/table/list-toolbar';
import { useListTable } from '@/components/table/use-list-table';
import { useRowExpansion } from '@/components/table/use-row-expansion';
import { useRowTarget } from '@/components/table/use-row-target';
import { useRowsContext } from '@/components/table/use-rows-context';
import { useTableLayout } from '@/components/table/use-table-layout';
import { useRenderHook } from '@/components/render-hook';
import { Skeleton } from '@/components/ui/skeleton';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { useFilterLabels } from '@/hooks/use-filter-labels';
import { useKept } from '@/hooks/use-kept';
import { useListSession } from '@/hooks/use-list-session';
import { useSelection } from '@/hooks/use-selection';
import { useSnapshot } from '@/hooks/use-snapshot';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';
import { usePanel } from '@/lib/panel-context';
import type { ClientTable } from '@/lib/table-features';

// A list's filters beside it, above, below or in a sidebar, load with the first list that has them.
const FiltersPanel = lazyExport(() => import('@/components/filters/table-filters'), 'FiltersPanel');
// A client-side table, with the features that sort and search its records in the browser.
const ClientDataTable = lazyExport(() => import('@/components/table/client-data-table'), 'ClientDataTable');
// The empty state and the filters' chips show only on some visits, so the list's first load leaves their code out.
const DataTableEmpty = lazyExport(() => import('@/components/table/data-table-empty'), 'DataTableEmpty');
const FilterIndicators = lazyExport(() => import('@/components/filters/filter-indicators'), 'FilterIndicators');
// Only a list with translatable columns shows it.
const ContentLocaleSwitcher = lazyExport(chunks.localeSwitcher, 'ContentLocaleSwitcher');

// A table that another page embeds keeps its state in the page's query string under `namespace`, as `posts[page]`,
// and reloads the page's prop `prop` alone.
export type EmbeddedTable = {
    namespace: string;
    prop: string;
    withoutPagination?: boolean;
    // No search, filters, View or chips: the table, its sort and its pages alone, as an answer in a narrow panel shows.
    withoutToolbar?: boolean;
    recordUrl: (record: ResourceRecord) => string;
    runnerFor: (record: ResourceRecord) => ActionRunner;
    url: string;
    runner: ActionRunner;
    // The embedding page's own actions for the table, as a relation manager's header actions: a toolbar that fills the
    // room it gets, between the search and Filters, or on a narrow list in a row of its own above them.
    actions?: ReactNode;
    source?: TableSource;
    choosing?: ChoosingTable;
    // Its heading's level under the embedding page's own headings.
    headingLevel?: HeadingLevel;
};

// A table on no page, such as a select's or a screen's, whose records a request of its own loads: `visit` asks for
// what the user changed, in place of a visit that reloads the page's prop.
type TableSource = {
    visit: (params: ListParams) => void;
    loading: boolean;
};

// A table that a select opens to choose from, which holds the choices, so that no cell links away from its form.
type ChoosingTable = {
    multiple: boolean;
    held: HeldSelection;
};

type Props = {
    resource: Resource;
    records: Records;
    can: RecordAbilities;
    recordUrls?: RecordUrls;
    recordActions?: RecordActionStates;
    bulkActions?: BulkActionNames;
    recordVersions?: RecordVersions;
    // The empty state offers the header actions that the table names, as the toolbar does those that run on no record.
    toolbarStates?: Record<string, RecordActionState>;
    headerActions?: ActionItem[];
    query: TableQuery;
    groups?: RecordGroup[] | null;
    summaries?: FooterSummaries | null;
    filterIndicators?: Record<string, FilterIndicator[]> | null;
    // Arrives as a deferred prop.
    tabCounts?: Record<string, number> | null;
    searchCapped?: boolean;
    canCreate?: boolean;
    // When the panel keeps saved views, with the page's URL, which tells the one that the list shows.
    savedViews?: SavedViews | null;
    url?: string;
    // The page's other props that read the list's query, such as its widgets', which each change of it reloads.
    queryProps?: string[];
    embedded?: EmbeddedTable;
    // A simple resource's rows open the list's modal through a partial reload of `only`, not the edit page.
    editInModal?: { url: (record: ResourceRecord) => string; only: string[] };
    // Draws a row's expansion from the row's own data, as the Activity page does, rather than the table's infolist.
    renderExpansion?: (record: ResourceRecord) => ReactNode;
};

const NO_RECORD_URLS: RecordUrls = {};
const NO_RECORD_ACTIONS: RecordActionStates = {};
const NO_STATES: RecordActionStates[string] = {};
const NO_BULK_ACTIONS: BulkActionNames = {};
const NO_RECORD_VERSIONS: RecordVersions = {};
const NO_QUERY_PROPS: string[] = [];
const NO_ACTIONS: ActionItem[] = [];

// The counts of the tabs and the summaries of every record come after the rows, and render the tabs and the footer
// alone.
export function DataTable({ tabCounts, summaries, ...list }: Props) {
    return (
        <TabCountsContext value={tabCounts}>
            <SummariesContext value={summaries}>
                <List {...list} />
            </SummariesContext>
        </TabCountsContext>
    );
}

type ListProps = Omit<Props, 'tabCounts' | 'summaries'>;

// A response that brings none of a list's props, such as the navigation's badges alone, leaves the list as it is.
// TanStack takes a table's features as it creates it, so a client-side table waits for its features' chunk and is
// built once, with them.
const List = memo(function List(props: ListProps) {
    if (props.resource.table.clientSide && !props.embedded)
        return (
            <Suspense fallback={<DataTableLoading resource={props.resource} />}>
                <ClientDataTable {...props} />
            </Suspense>
        );
    return <ListTable {...props} />;
});

export function DataTableLoading({ resource }: { resource: Resource }) {
    const t = useTranslator();
    const narrow = useIsBelow('sm');
    const label = t('table.loading', { label: resource.pluralModelLabel });
    if (showsCards(resource, narrow)) return <CardsLoading label={label} />;
    const columns = Math.min(Math.max(resource.table.columns.length, 1), 4);
    return (
        <div role="status" className="flex flex-col divide-y overflow-hidden rounded-xl border bg-card">
            <span className="sr-only">{label}</span>
            {Array.from({ length: SKELETON_ROWS + 1 }, (_, row) => (
                <div key={row} aria-hidden className="flex gap-4 px-3 py-3">
                    {Array.from({ length: columns }, (_, column) => (
                        <Skeleton key={column} className="h-4 flex-1 motion-reduce:animate-none" />
                    ))}
                </div>
            ))}
        </div>
    );
}

// A row of every column would scroll sideways on a phone, so there each record is a card, unless the table opts out,
// and a table with a columns layout lays its records out as cards at every width.
function showsCards(resource: Resource, narrow: boolean) {
    return (
        (resource.table.columnsLayout ?? []).length > 0 || (narrow && resource.table.withoutStackedOnMobile !== true)
    );
}

export function ListTable({
    resource: schema,
    records,
    can,
    recordUrls = NO_RECORD_URLS,
    recordActions = NO_RECORD_ACTIONS,
    bulkActions = NO_BULK_ACTIONS,
    recordVersions = NO_RECORD_VERSIONS,
    toolbarStates = NO_STATES,
    headerActions = NO_ACTIONS,
    query,
    groups,
    filterIndicators,
    searchCapped = false,
    canCreate = false,
    savedViews,
    url = '',
    queryProps = NO_QUERY_PROPS,
    embedded,
    editInModal,
    renderExpansion,
    client,
}: ListProps & { client?: ClientTable }) {
    const panel = usePanel();
    const t = useTranslator();
    // An embedded table's reload brings its schema anew with its records.
    const resource = useKept(schema);
    const base = `${panel.path}/${resource.slug}`;
    const listBase = listUrl(panel.path, resource);
    const narrow = useIsBelow('sm');
    const cards = showsCards(resource, narrow);
    // A client-side table sorts and searches in the browser, and a list that scrolls infinitely joins its pages.
    const infinite = !!resource.table.infiniteScroll && !embedded;
    const expansion = useRowExpansion({ resource, base: listBase, embedded: !!embedded, renderExpansion });
    const { expands } = expansion;
    const rules = useRowTarget({
        resource,
        records,
        can,
        recordUrls,
        recordActions,
        bulkActions,
        base,
        panelPath: panel.path,
        embedded: !!embedded,
        editInModal,
        expands,
    });
    const { key, selectable } = rules;
    const { layout, setLayout, schemaColumns, shownColumns, linkColumns, title, columnPinning, ...elements } =
        useTableLayout({ resource, base: listBase, namespace: embedded?.namespace, narrow, expands });
    // The render hooks of each row's actions share the actions' cell, whose column stays out while no row of the page
    // has anything to put in it.
    const hasRowHooks =
        useRenderHook('tableRecordActionsBefore').length + useRenderHook('tableRecordActionsAfter').length > 0;
    const rowActions = actionsOf(resource.table.recordActions);
    const showsActions =
        records.data.length > 0 &&
        (hasRowHooks ||
            records.data.some((record) => rowActions.some((action) => recordActions[key(record)]?.[action.name])));
    const filters = query.filters;
    const labels = useFilterLabels(resource.table.filters, filters, listBase);
    const listRunner = useActionRunner({
        slug: resource.slug,
        resourceUrl: base,
        ...(!embedded && { deepLinks: resource.table.recordActions, uploads: { resource: resource.slug } }),
    });
    // A reorderable table's rows move by their handles while the user reorders them, in the table's own order, which a
    // search, a filter or a sort ends.
    const reorderable = !!resource.table.reorderable && !embedded && !cards;
    const [reorderingOn, setReordering] = useState(false);
    const inTableOrder = listsTableOrder(query, resource.table);
    const reordering = reorderable && reorderingOn && inTableOrder;
    if (reorderingOn && !reordering) setReordering(false);
    // The View page of the record that a row previews, in a modal, which stays mounted as it closes.
    const [preview, setPreview] = useState<{ key: string; open: boolean } | null>(null);
    const views = embedded ? null : savedViews;
    const session = useListSession({
        resource,
        base: listBase,
        query,
        records,
        searchCapped,
        hasDefaultView: !!views && opensDefaultView(views.views),
        queryProps,
        embedded,
        load: embedded?.source?.visit,
    });
    const { loading: visiting, searched } = useSnapshot(session, (snapshot) => snapshot);
    const loading = embedded?.source?.loading ?? visiting;

    const { table, sorting, rows, paged, runs, shownRows, rowIndexes, isCollapsed, groupProps } = useListTable({
        resource,
        records,
        query,
        groups,
        client,
        infinite,
        rules,
        expands,
        layout,
        setLayout,
        columnPinning,
        reordering,
        showsActions,
        sortBy: session.sort,
    });
    const selection = useSelection({
        query,
        rows: rows.filter((row) => rules.isSelectable(row.original)).map((row) => row.id),
        versions: recordVersions,
        held: embedded?.choosing?.held,
    });
    const list = useRef<HTMLDivElement>(null);
    const { rows: rowsContext, stateOf } = useRowsContext({
        list,
        resource,
        records,
        recordActions,
        recordVersions,
        base,
        listBase,
        panelPath: panel.path,
        embedded,
        runner: listRunner,
        selection,
        shownRows,
        linkColumns,
        title,
        cards,
        infinite,
        rules,
        expansion,
        hasRowHooks,
        reordering,
        onPreview: (key) => setPreview({ key, open: true }),
    });

    const menuItems = (group: ActionGroup, { row: key, trigger }: MenuTarget) => {
        const row = shownRows.find((row) => row.id === key);
        return row && rowsContext.menuItems(stateOf(row), group, trigger);
    };

    // A table without its toolbar keeps the query that it came with, so its empty state offers no Reset.
    const toolbar = !embedded?.withoutToolbar;
    const narrowed =
        toolbar && (!!query.search || Object.keys(query.searchColumns).length > 0 || Object.keys(filters).length > 0);
    // The filters open behind a button, unless the table lays them out beside the list, which they then are once the
    // list's region is wide enough for both, from `besideFrom`'s container size.
    const filtersLayout = resource.table.filtersLayout;
    const hasFilters = toolbar && resource.table.filters.length > 0;
    const beside = hasFilters ? besideFrom(filtersLayout) : null;
    const filtersSide = beside ? sidebarSide(filtersLayout) : null;
    const filterProps = {
        table: resource.table,
        layout: filtersLayout,
        values: filters,
        labels,
        optionsUrl: listBase,
        onApply: session.filter,
        onReset: session.reset,
    };
    // The filters' place while their controls load: a row of them, as tall as a filter's label and control.
    const filtersLoading = <Skeleton aria-hidden="true" className="h-16 w-full" />;
    const filtersPanel = (
        <div className="hidden @3xl/list:block">
            <Suspense fallback={filtersLoading}>
                <FiltersPanel {...filterProps} />
            </Suspense>
        </div>
    );
    const empty = (
        <Suspense>
            <DataTableEmpty
                resource={resource}
                narrowed={narrowed}
                createUrl={canCreate && !embedded && !editInModal ? `${base}/create` : null}
                headerActions={headerActions}
                states={toolbarStates}
                onReset={session.reset}
            />
        </Suspense>
    );
    const rowsBody = cards ? (
        <ListCards
            resource={resource}
            stateOf={stateOf}
            runs={runs}
            isEmpty={rows.length === 0}
            selectable={selectable && embedded?.choosing?.multiple !== false}
            loading={loading}
            columns={shownColumns}
            linkColumn={linkColumns[0]}
            isCollapsed={isCollapsed}
            groupProps={groupProps}
            empty={empty}
        />
    ) : (
        <DataTableGrid
            table={table}
            resource={resource}
            layout={layout}
            schemaColumns={schemaColumns}
            runs={runs}
            multiSort={
                sorting.length > 1 && shownColumns.some((column) => column.name === sorting[0].id && column.sortable)
            }
            loading={loading}
            tableRef={elements.tableElement}
            stateOf={stateOf}
            rowIndexes={rowIndexes}
            groupProps={groupProps}
            isCollapsed={isCollapsed}
            empty={empty}
            reordering={reordering ? { base } : undefined}
        />
    );
    // The scroll comes with the table's own code: a lazy one would mount the rows again as it loaded, taking the focus.
    const content = infinite ? <DataTableScroll props={RECORD_PROPS}>{rowsBody}</DataTableScroll> : rowsBody;

    // An embedded table shows the content locale of the page that embeds it.
    const locales = embedded ? undefined : resource.table.locales;
    const listBody = (
        <>
            {locales && (
                <Suspense fallback={<Skeleton aria-hidden="true" className="h-control w-48" />}>
                    <ContentLocaleSwitcher
                        locales={locales.available}
                        value={query.locale ?? locales.active}
                        onChange={session.showLocale}
                    />
                </Suspense>
            )}
            {toolbar && (
                <ListToolbar
                    resource={resource}
                    base={listBase}
                    embedded={embedded}
                    infinite={infinite}
                    scrolledOn={infinite && records.data.length > records.per_page}
                    narrow={narrow}
                    selection={selection}
                    records={records}
                    query={query}
                    runner={listRunner}
                    toolbarStates={toolbarStates}
                    bulkActions={bulkActions}
                    onDeselected={() => elements.tableElement.current?.caption?.focus()}
                    reorder={reorderable ? { reordering, onToggle: setReordering, inTableOrder } : undefined}
                    filters={hasFilters ? filterProps : undefined}
                    beside={beside}
                    shownColumns={shownColumns}
                    layout={layout}
                    onLayout={setLayout}
                    measure={elements.widthOf}
                    title={title}
                    onSort={session.sort}
                    onGroup={session.group}
                    savedViews={views}
                    url={url}
                    onApplyView={session.open}
                    searched={searched}
                    onSearch={session.search}
                />
            )}

            {beside === '3xl' && filtersLayout !== 'belowContent' && filtersPanel}

            {toolbar && resource.table.filters.some((filter) => filters[filter.name] !== undefined) && (
                <Suspense>
                    <FilterIndicators
                        filters={resource.table.filters}
                        values={filters}
                        labels={labels}
                        indicators={filterIndicators ?? undefined}
                        onChange={session.changeFilter}
                        onReset={session.reset}
                    />
                </Suspense>
            )}

            <RecordsContext value={records}>
                <RowsContext value={rowsContext}>
                    <SharedTips>
                        <SharedMenus groups={rowsContext.menus} items={menuItems}>
                            {content}
                        </SharedMenus>
                    </SharedTips>
                </RowsContext>
            </RecordsContext>

            {searchCapped && (
                <p role="status" className="text-sm text-muted-foreground">
                    {t('table.search_capped')}
                </p>
            )}

            {!embedded?.withoutPagination && !infinite && (
                <DataTablePagination
                    records={paged}
                    table={resource.table}
                    searchCapped={searchCapped}
                    label={
                        embedded
                            ? t('table.pagination.label_of', {
                                  table: resource.table.heading ?? resource.navigationLabel,
                              })
                            : t('table.pagination.label')
                    }
                    onChange={session.visit}
                />
            )}

            {beside && filtersLayout === 'belowContent' && filtersPanel}
        </>
    );
    return (
        <ListFrame
            ref={list}
            resource={resource}
            embedded={!!embedded}
            headingLevel={embedded?.headingLevel}
            savedViews={views}
            url={url}
            onLayout={setLayout}
            tab={shownTab(resource.table, query)}
            onTab={session.showTab}
            sidebar={
                filtersSide && {
                    side: filtersSide,
                    content: (
                        <Suspense fallback={filtersLoading}>
                            <FiltersPanel {...filterProps} />
                        </Suspense>
                    ),
                }
            }
            modals={
                <>
                    {!embedded && listRunner.modal}
                    {preview && (
                        <ViewModal
                            resourceUrl={base}
                            recordKey={preview.key}
                            open={preview.open}
                            onOpenChange={(open) => setPreview({ ...preview, open })}
                            finalFocus={() => null}
                            onClosed={() => setPreview(null)}
                        />
                    )}
                </>
            }
        >
            {listBody}
        </ListFrame>
    );
}
