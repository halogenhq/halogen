import { listUrl, recordTitle, type ActionGroup, type Column } from '@halogenhq/core';
import { actionsOf } from '@halogenhq/core/action-run';
import { promotedFilters } from '@halogenhq/core/filters';
import {
    carriedList,
    chosenQuery,
    focusList,
    isBareList,
    isBlankList,
    isNarrowed,
    isSelecting,
    listsTableOrder,
    opensDefaultView,
    RECORD_PROPS,
    rowRules,
    showsCards,
    shownTab,
    shownView,
    withoutTools,
    levelUnder,
} from '@halogenhq/core/table';
import { announce } from '@ui-sdk/core';
import { memo, useMemo, useRef, useState } from 'react';
import { FilterIndicators } from '@/components/filters/filter-indicators';
import { UnreadFilters } from '@/components/filters/unread-filters';
import { Suspense } from '@/components/suspense';
import { SharedMenus, type MenuTarget } from '@/components/actions/action-group-menu';
import { useActionRunner } from '@/components/actions/action-runner';
import { ViewModal } from '@/components/actions/view-modal';
import { RecordsContext } from '@/components/columns/text-column';
import { FileProps } from '@/components/files/file-refresh';
import { SharedTips } from '@/components/patterns/tip';
import { RowsContext, SelectPageCheckbox } from '@/components/table/data-table-cells';
import { DataTableLoading } from '@/components/table/data-table-loading';
import { DataTablePagination } from '@/components/table/data-table-pagination';
import {
    NO_ACTIONS,
    NO_BULK_ACTIONS,
    NO_QUERY_PROPS,
    NO_RECORD_ACTIONS,
    NO_RECORD_URLS,
    NO_RECORD_VERSIONS,
    NO_STATES,
    type DataTableProps,
} from '@/components/table/data-table-props';
import { DataTableScroll } from '@/components/table/data-table-scroll';
import { SummariesContext, TabCountsContext } from '@/components/table/late-props';
import { ListCardBand, ListFrame } from '@/components/table/list-frame';
import { listFilters } from '@/components/table/list-filters';
import { CardsLoading } from '@/components/table/list-cards';
import { ListRows } from '@/components/table/list-rows';
import { ListToolbar } from '@/components/table/list-toolbar';
import { SelectionStrip } from '@/components/table/selection-strip';
import { useListTable } from '@/components/table/use-list-table';
import { useRecordTree } from '@/components/table/use-record-tree';
import { useRowExpansion } from '@/components/table/use-row-expansion';
import { useRowsContext } from '@/components/table/use-rows-context';
import { useTableLayout } from '@/components/table/use-table-layout';
import { useRenderHook } from '@/components/render-hook';
import { Skeleton } from '@/components/ui/skeleton';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { useFilterLabels } from '@/hooks/use-filter-labels';
import { useKept } from '@/hooks/use-kept';
import { useKeptFocus } from '@/hooks/use-kept-focus';
import { useListSession } from '@/hooks/use-list-session';
import { useClearOnEscape, useSelection } from '@/hooks/use-selection';
import { useSlot } from '@/hooks/use-slot';
import { useSnapshot } from '@/hooks/use-snapshot';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';
import { usePanel } from '@/lib/panel-context';
import type { ClientTable } from '@/lib/table-features';

// A client-side table, with the features that sort and search its records in the browser.
const ClientDataTable = lazyExport(() => import('@/components/table/client-data-table'), 'ClientDataTable');
// A board's columns and the drag and drop of its cards.
const DataTableBoard = lazyExport(() => import('@/components/table/data-table-board'), 'DataTableBoard');
// The saved views' menu loads with a list that keeps them.
const SavedViewsMenu = lazyExport(() => import('@/components/table/saved-views-menu'), 'SavedViewsMenu');
// The calendar with its library and stylesheet.
const DataTableCalendar = lazyExport(chunks.tableCalendar, 'DataTableCalendar');
// The planner, with a library and a stylesheet of its own.
const DataTablePlanner = lazyExport(chunks.tablePlanner, 'DataTablePlanner');
// Only a list with translatable columns shows it.
const ContentLocaleSwitcher = lazyExport(chunks.localeSwitcher, 'ContentLocaleSwitcher');

// The counts of the tabs and the summaries of every record come after the rows, and render the tabs and the footer
// alone.
export function DataTable({ tabCounts, summaries, ...list }: DataTableProps) {
    return (
        <TabCountsContext value={tabCounts}>
            <SummariesContext value={summaries}>
                <List {...list} />
            </SummariesContext>
        </TabCountsContext>
    );
}

const NO_COLUMNS: Column[] = [];

type ListProps = Omit<DataTableProps, 'tabCounts' | 'summaries'>;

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
    boardColumns,
    plannerRows,
    recordParents,
    filterForms,
    filterIndicators,
    searchCapped = false,
    canCreate = false,
    savedViews,
    url = '',
    queryProps = NO_QUERY_PROPS,
    embedded,
    editInModal,
    renderExpansion,
    canExpand,
    client,
}: ListProps & { client?: ClientTable }) {
    const panel = usePanel();
    const t = useTranslator();
    // An embedded table's reload brings its schema anew with its records.
    const resource = useKept(schema);
    const base = `${panel.path}/${resource.slug}`;
    const listBase = listUrl(panel.path, resource);
    // A relation manager's filters are its own, which its related resource's list may lack.
    const filtersUrl = embedded?.url || listBase;
    const phone = useIsBelow('sm');
    const narrow = phone || !!embedded?.isNarrow;
    const board = !embedded && query.layout === 'board' && boardColumns ? resource.table.board : undefined;
    const calendar = query.layout === 'calendar' ? resource.table.calendar : undefined;
    const planner = query.layout === 'planner' && plannerRows ? resource.table.planner : undefined;
    const inDays = !!calendar || !!planner;
    const cards = !!board || showsCards(resource, narrow);
    // A client-side table sorts and searches in the browser, and a list that scrolls infinitely joins its pages.
    const infinite = !!resource.table.infiniteScroll && !embedded;
    // A reload of a list that joins its pages brings one of them alone, and a table on no page has no prop.
    const joined = infinite || !!embedded?.source;
    const prop = embedded?.prop;
    const fileProps = useMemo(() => (joined ? null : prop ? [prop] : RECORD_PROPS), [joined, prop]);
    const expansion = useRowExpansion({
        resource,
        records,
        base: listBase,
        embedded: !!embedded,
        renderExpansion,
        canExpand,
    });
    const { expands } = expansion;
    const isEmbedded = !!embedded;
    const chosen = useMemo(() => chosenQuery(query, url, isEmbedded), [query, url, isEmbedded]);
    const carried = useMemo(() => (embedded ? undefined : carriedList(resource, query)), [embedded, resource, query]);
    const embeddedRows = embedded?.rows;
    const rules = useMemo(
        () =>
            rowRules({
                resource,
                records,
                can,
                recordUrls,
                recordActions,
                list: carried,
                bulkActions,
                base,
                panelPath: panel.path,
                embedded: embeddedRows,
                editInModal,
                expands,
            }),
        [
            resource,
            records,
            can,
            recordUrls,
            recordActions,
            carried,
            bulkActions,
            base,
            panel.path,
            embeddedRows,
            editInModal,
            expands,
        ],
    );
    const { key, selectable } = rules;
    const inTableOrder = listsTableOrder(query, resource.table);
    const { ordered, nesting } = useRecordTree(
        records,
        !embedded && !board && !inDays && inTableOrder ? (recordParents ?? null) : null,
        rules,
        resource.recordRouteKeyName,
    );
    const {
        layout,
        setLayout,
        schemaColumns,
        columns: {
            shown: shownColumns,
            links: linkColumns,
            recordTitle: recordTitleColumn,
            title,
            pinning: columnPinning,
        },
        ...elements
    } = useTableLayout({ resource, base: listBase, namespace: embedded?.namespace, narrow, expands });
    // The render hooks of each row's actions share the actions' cell, whose column stays out while no row of the page
    // has anything to put in it.
    const hasRowHooks =
        useRenderHook('tableRecordActionsBefore').length + useRenderHook('tableRecordActionsAfter').length > 0;
    const rowActions = actionsOf(resource.table.recordActions);
    const showsActions =
        records.data.length > 0 &&
        (hasRowHooks ||
            records.data.some((record) => rowActions.some((action) => recordActions[key(record)]?.[action.name])));
    const listRunner = useActionRunner({
        slug: resource.slug,
        resourceUrl: base,
        ...(!embedded && { deepLinks: resource.table.recordActions, uploads: { resource: resource.slug } }),
    });
    // A reorderable table's rows move by their handles while the user reorders them, in the table's own order, which a
    // search, a filter or a sort ends.
    const reorderable = !!resource.table.reorderable && !embedded && !cards && !inDays;
    const [reorderingOn, setReordering] = useState(false);
    const isInOrder = inTableOrder && (!resource.table.tree || !!nesting);
    const reordering = reorderable && reorderingOn && isInOrder;
    if (reorderingOn && !reordering) setReordering(false);
    // The View page of the record that a row previews, in a modal, which stays mounted as it closes.
    const [preview, setPreview] = useState<{ key: string; title?: string; open: boolean } | null>(null);
    const views = embedded ? null : savedViews;
    const session = useListSession({
        resource,
        base: listBase,
        query: chosen,
        records,
        searchCapped,
        hasDefaultView: !!views && opensDefaultView(views.views),
        queryProps,
        embedded,
        load: embedded?.source?.visit,
        loading: embedded?.source?.loading,
    });
    const { loading: visiting, pending, searched } = useSnapshot(session, (snapshot) => snapshot);
    const loading = embedded?.source?.loading ?? visiting;
    const filters = query.filters;
    const askedFilters = pending.filters ?? filters;
    const labels = useFilterLabels(resource.table.filters, askedFilters, filtersUrl);

    const { table, rows, paged, runs, shownRows, rowIndexes, isCollapsed, groupProps } = useListTable({
        resource,
        records: ordered,
        query,
        sort: pending.sort ?? query.sort,
        groups,
        client,
        infinite,
        rules,
        expands,
        layout,
        setLayout,
        columnPinning,
        reordering,
        open: nesting?.open,
        showsActions,
        sortBy: session.sort,
    });
    const openPreview = (key: string) => {
        const row = shownRows.find(({ id }) => id === key);
        setPreview({ key, title: row && recordTitle(resource, row.original), open: true });
    };
    const clientSummaries = useMemo(
        () =>
            client?.summaries(
                resource.table.columns,
                records,
                rows.map((row) => row.original),
            ),
        [client, resource.table.columns, records, rows],
    );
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
        carried,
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
        nesting,
        treeColumn: recordTitleColumn ?? title ?? shownColumns[0]?.name,
        reordering,
        onPreview: openPreview,
    });

    const menuItems = (group: ActionGroup, { row: key, trigger }: MenuTarget) => {
        const row = shownRows.find((row) => row.id === key);
        return row && rowsContext.menuItems(stateOf(row), group, trigger);
    };

    const isCard = !embedded || !!embedded.isCard || !!embedded.isOnCard;
    // A table without its toolbar keeps the query that it came with, so its empty state offers no Reset.
    const toolbar = !embedded?.withoutToolbar;
    const slot = useSlot();
    const bar =
        toolbar && !reordering && (resource.table.toolbarActions.length > 0 || resource.table.selectable)
            ? slot
            : undefined;
    // The focus stays where it is, but in the bar, which goes with the selection.
    const clearSelection = (fromBar: boolean) => {
        if (!isSelecting(selection.getSnapshot())) return;
        const [selected] = selection.getSnapshot().keys;
        selection.clear();
        announce(t('table.selection.cleared'));
        if (!fromBar) return;
        const checkbox = list.current?.querySelector<HTMLElement>('[data-select-page]');
        if (checkbox) checkbox.focus();
        else focusList(list.current, selected);
    };
    useClearOnEscape(list, !!bar, () => clearSelection(!!bar?.getSnapshot()?.contains(document.activeElement)));
    const narrowed = toolbar && isNarrowed(query, resource.table);
    const isBare = isBareList(resource, records, query);
    const isBlank = !embedded && isBlankList(resource, records, query);
    const toolbarResource = useMemo(() => (isBare ? withoutTools(resource) : resource), [isBare, resource]);
    useKeptFocus(list, isBare, !loading && records?.data.length === 0);
    const { tabs } = resource.table;
    const shown = shownTab(resource.table, query);
    const emptyTab =
        shown === shownTab(resource.table, { ...query, tab: null })
            ? undefined
            : tabs?.find((tab) => tab.name === shown);
    // The chips stay mounted once a filter filters the list, since one may be open as its last value goes.
    const isFiltered = resource.table.filters.some((filter) => filters[filter.name] !== undefined);
    const [filtered, setFiltered] = useState(isFiltered);
    if (isFiltered && !filtered) setFiltered(true);
    const filtersLayout = resource.table.filtersLayout;
    const { beside, ...listed } = listFilters(
        {
            table: toolbarResource.table,
            layout: filtersLayout,
            values: askedFilters,
            labels,
            forms: filterForms ?? undefined,
            optionsUrl: filtersUrl,
            onApply: session.filter,
            onReset: session.reset,
        },
        toolbar,
    );
    // The view that the list was last in, which a change of the list leaves the user in.
    const [chosenView, setChosenView] = useState<string>();
    const shownSaved = views
        ? shownView(views.views, { url, layout, columns: resource.table.columns }, chosenView)
        : undefined;
    if (shownSaved && !shownSaved.isEdited && shownSaved.view.id !== chosenView) setChosenView(shownSaved.view.id);
    const hasTabs = !!tabs?.length;
    const viewsMenu = views && (!isBare || views.views.length > 0) && (
        <Suspense fallback={<Skeleton aria-hidden="true" className="h-8 w-28" />}>
            <SavedViewsMenu
                views={views}
                shown={shownSaved}
                url={url}
                base={listBase}
                layout={layout}
                onApply={session.open}
                onLayout={setLayout}
                variant={narrow ? 'outline' : 'ghost'}
                // Its label ends at the edge of the tabs' row, which nothing follows it in.
                className={cn(narrow ? 'w-full justify-start' : hasTabs && '-me-2.5')}
            />
        </Suspense>
    );
    const rowsBody = (
        <ListRows
            cards={cards}
            table={table}
            resource={resource}
            layout={layout}
            schemaColumns={schemaColumns}
            recordTitleColumn={recordTitleColumn}
            runs={runs}
            isEmpty={rows.length === 0}
            selectable={selectable && embedded?.choosing?.multiple !== false}
            columns={shownColumns}
            linkColumn={linkColumns[0]}
            loading={loading}
            isBrief={embedded?.isNarrow}
            groupLevel={embedded || resource.table.heading ? levelUnder(embedded?.headingLevel ?? 'h2') : 'h2'}
            tableRef={elements.tableElement}
            bar={bar}
            stateOf={stateOf}
            rowIndexes={rowIndexes}
            groupProps={groupProps}
            isCollapsed={isCollapsed}
            nesting={nesting}
            reordering={reordering ? { base, rules, versions: recordVersions } : undefined}
            emptyState={{
                resource,
                narrowed,
                tab: emptyTab?.label,
                isBlank,
                canCreate,
                isSimple: !!editInModal,
                url,
                headerActions,
                states: toolbarStates,
                onReset: session.reset,
            }}
        />
    );
    // The scroll comes with the table's own code: a lazy one would mount the rows again as it loaded, taking the focus.
    const boardBody = board && boardColumns && rows.length > 0 && (
        <Suspense fallback={<CardsLoading label={t('table.loading', { label: resource.pluralModelLabel })} />}>
            <DataTableBoard
                isOnCard={isCard}
                resource={resource}
                base={base}
                board={board}
                columns={boardColumns}
                records={records}
                query={query}
                cards={shownRows.map(stateOf)}
                shownColumns={shownColumns}
                linkColumn={linkColumns[0]}
                loading={loading}
                narrow={narrow}
                ordered={!!resource.table.reorderable && inTableOrder}
                onVisit={session.visit}
            />
        </Suspense>
    );
    // A period without records still shows its days.
    const calendarBody = calendar && (
        <Suspense fallback={<Skeleton aria-hidden="true" className="h-[70svh]" />}>
            <DataTableCalendar
                resource={resource}
                base={base}
                panelPath={panel.path}
                calendar={calendar}
                records={records}
                can={can}
                recordUrls={recordUrls}
                list={carried}
                query={chosen}
                rows={shownRows.map(stateOf)}
                loading={loading}
                createUrl={canCreate && !embedded && !editInModal ? `${base}/create` : null}
                onVisit={session.visit}
                onPreview={openPreview}
            />
        </Suspense>
    );
    const plannerBody = planner && plannerRows && (
        <Suspense fallback={<Skeleton aria-hidden="true" className="h-[70svh]" />}>
            <DataTablePlanner
                resource={resource}
                base={base}
                panelPath={panel.path}
                planner={planner}
                plannerRows={plannerRows}
                records={records}
                can={can}
                recordUrls={recordUrls}
                list={carried}
                query={query}
                rows={shownRows.map(stateOf)}
                loading={loading}
                createUrl={canCreate && !embedded && !editInModal ? `${base}/create` : null}
                onVisit={session.visit}
                onPreview={openPreview}
            />
        </Suspense>
    );
    const body = infinite ? (
        <DataTableScroll props={RECORD_PROPS}>{rowsBody}</DataTableScroll>
    ) : (
        calendarBody || plannerBody || boardBody || rowsBody
    );
    const content =
        toolbar && (cards || inDays) ? (
            <>
                {board && body}
                <SelectionStrip
                    selection={selection}
                    bar={bar}
                    selectPage={
                        cards &&
                        !board &&
                        !inDays &&
                        rows.length > 0 &&
                        selectable &&
                        embedded?.choosing?.multiple !== false ? (
                            <SelectPageCheckbox />
                        ) : undefined
                    }
                    sticky={!embedded?.choosing}
                    below={!!board}
                />
                {!board && body}
            </>
        ) : (
            body
        );

    // An embedded table shows the content locale of the page that embeds it.
    const locales = embedded ? undefined : resource.table.locales;
    const chips = toolbar && filtered && !isBare && (
        <FilterIndicators
            filters={resource.table.filters}
            values={filters}
            labels={labels}
            forms={filterForms ?? undefined}
            indicators={filterIndicators ?? undefined}
            promoted={promotedFilters(resource.table)}
            optionsUrl={filtersUrl}
            onChange={session.changeFilter}
            onReset={session.reset}
        />
    );
    // Filters laid out above the list stand between its toolbar and their chips.
    const chipsInToolbar = beside !== '3xl';
    const listBody = (
        <>
            <ListCardBand>
                {embedded?.header}
                {locales && (
                    <Suspense fallback={<Skeleton aria-hidden="true" className="h-7 w-48" />}>
                        <ContentLocaleSwitcher
                            locales={locales.available}
                            value={query.locale ?? locales.active}
                            onChange={session.showLocale}
                        />
                    </Suspense>
                )}
                {toolbar && (
                    <ListToolbar
                        resource={toolbarResource}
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
                        bar={bar}
                        onClear={() => clearSelection(true)}
                        onDeselected={() => focusList(list.current)}
                        reorder={
                            reorderable && !isBare
                                ? { reordering, onToggle: setReordering, inTableOrder: isInOrder, nested: !!nesting }
                                : undefined
                        }
                        filters={listed.props}
                        beside={beside}
                        shownColumns={isBare ? NO_COLUMNS : shownColumns}
                        layout={layout}
                        onLayout={setLayout}
                        measure={elements.widthOf}
                        title={title}
                        onSort={session.sort}
                        onGroup={session.group}
                        onListLayout={session.showLayout}
                        viewsMenu={narrow || !hasTabs ? viewsMenu : undefined}
                        chips={chipsInToolbar && chips}
                        searched={searched}
                        onSearch={session.search}
                    />
                )}

                {beside === '3xl' && filtersLayout !== 'belowContent' && listed.inline}

                {!chipsInToolbar && chips}
                {!embedded?.source && (
                    <UnreadFilters filters={resource.table.filters} kept={filters} namespace={embedded?.namespace} />
                )}
            </ListCardBand>

            <FileProps value={fileProps}>
                <RecordsContext value={records}>
                    <RowsContext value={rowsContext}>
                        <SharedTips>
                            <SharedMenus groups={rowsContext.menus} items={menuItems}>
                                {client ? (
                                    <SummariesContext value={clientSummaries}>{content}</SummariesContext>
                                ) : (
                                    content
                                )}
                            </SharedMenus>
                        </SharedTips>
                    </RowsContext>
                </RecordsContext>
            </FileProps>

            {searchCapped && (
                <ListCardBand>
                    <p role="status" className="text-sm text-muted-foreground">
                        {t('table.search_capped')}
                    </p>
                </ListCardBand>
            )}

            {!embedded?.withoutPagination && !infinite && !board && !inDays && (
                <DataTablePagination
                    records={paged}
                    resource={resource}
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

            {beside && filtersLayout === 'belowContent' && <ListCardBand>{listed.inline}</ListCardBand>}
        </>
    );
    return (
        <ListFrame
            ref={list}
            resource={resource}
            embedded={!!embedded}
            isCard={isCard}
            isFlush={embedded?.isOnCard}
            narrow={narrow}
            headingLevel={embedded?.headingLevel}
            headingEnd={embedded?.headingEnd}
            savedViews={views}
            url={url}
            onLayout={setLayout}
            viewsMenu={!narrow && hasTabs ? viewsMenu : undefined}
            tab={pending.tab ?? shown}
            onTab={session.showTab}
            sidebar={listed.sidebar}
            modals={
                <>
                    {!embedded && listRunner.modal}
                    {preview && (
                        <ViewModal
                            resourceUrl={base}
                            recordKey={preview.key}
                            record={preview.title}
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
