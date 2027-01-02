<script module lang="ts">
    import FilterIndicators from '@/components/filters/filter-indicators.svelte';
    import UnreadFilters from '@/components/filters/unread-filters.svelte';
    import { lazyPart } from '@/lib/lazy';

    // A list's filters above, below or in a sidebar load with the first list that has them there.
    const FiltersPanel = lazyPart(
        () => import('@/components/filters/table-filters/filters-panel.svelte'),
        'FiltersPanel',
    );
    // A board's columns and the drag and drop of its cards.
    const DataTableBoard = lazyPart(
        () => import('@/components/table/data-table-board/data-table-board.svelte'),
        'DataTableBoard',
    );
    // The saved views' menu loads with a list that keeps them.
    const SavedViewsMenu = lazyPart(
        () => import('@/components/table/saved-views-menu/saved-views-menu.svelte'),
        'SavedViewsMenu',
    );
    // The calendar with its library and stylesheet.
    const DataTableCalendar = lazyPart(
        () => import('@/components/table/data-table-calendar.svelte'),
        'DataTableCalendar',
    );
    // The planner, with a library and a stylesheet of its own.
    const DataTablePlanner = lazyPart(() => import('@/components/table/data-table-planner.svelte'), 'DataTablePlanner');
    // Only a list with translatable columns shows it.
    const ContentLocaleSwitcher = lazyPart(
        () => import('@/components/form/content-locale-switcher.svelte'),
        'ContentLocaleSwitcher',
    );
</script>

<script lang="ts">
    import { listUrl, recordTitle, type ActionGroup } from '@halogenhq/core';
    import { actionsOf } from '@halogenhq/core/action-run';
    import { besideFrom, promotedFilters, sidebarSide } from '@halogenhq/core/filters';
    import {
        carriedList,
        chosenQuery,
        focusList,
        isBareList,
        isBlankList,
        takeBackFocus,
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
    import { getContext, setContext, tick, untrack } from 'svelte';
    import { SharedMenus, type MenuTarget } from '@/components/actions/action-group-menu';
    import { ActionRunnerModal, useActionRunner } from '@/components/actions/action-runner';
    import { RowMenuItems } from '@/components/actions/record-actions';
    import ViewModal from '@/components/actions/view-modal.svelte';
    import { RECORDS } from '@/components/columns/text-column';
    import FileProps from '@/components/files/file-props.svelte';
    import { SharedTips } from '@/components/patterns/tip';
    import { useRenderHook } from '@/components/render-hook';
    import Suspense from '@/components/suspense.svelte';
    import { ROWS, SelectPageCheckbox } from '@/components/table/data-table-cells';
    import DataTablePagination from '@/components/table/data-table-pagination/data-table-pagination.svelte';
    import type { DataTableSlots, ListProps } from '@/components/table/data-table-props';
    import DataTableScroll from '@/components/table/data-table-scroll.svelte';
    import type { FooterSummaries } from '@/components/table/data-table-summary/summaries';
    import { SUMMARIES } from '@/components/table/late-props';
    import { CardsLoading } from '@/components/table/list-cards';
    import { ListCardBand, ListFrame } from '@/components/table/list-frame';
    import ListRows from '@/components/table/list-rows.svelte';
    import ListToolbar from '@/components/table/list-toolbar.svelte';
    import { SELECTION_PLACE, type SelectionPlace } from '@/components/table/selection-place';
    import SelectionStrip from '@/components/table/selection-strip.svelte';
    import { useListTable } from '@/components/table/use-list-table.svelte';
    import { useRecordTree } from '@/components/table/use-record-tree.svelte';
    import { useRowExpansion } from '@/components/table/use-row-expansion.svelte';
    import { useRowsContext } from '@/components/table/use-rows-context.svelte';
    import { useTableLayout } from '@/components/table/use-table-layout.svelte';
    import { Skeleton } from '@/components/ui/skeleton';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import type { ClientTable } from '@/lib/table-features';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';
    import { useFilterLabels } from '@/lib/use-filter-labels.svelte';
    import { useKept } from '@/lib/use-kept.svelte';
    import { useListSession } from '@/lib/use-list-session.svelte';
    import { useMovedFocus } from '@/lib/use-moved-focus.svelte';
    import { useClearOnEscape, useSelection } from '@/lib/use-selection.svelte';
    import { useSnapshot } from '@/lib/use-snapshot.svelte';

    let {
        client,
        resource: given,
        records,
        query,
        can,
        canCreate,
        editInModal,
        groups,
        recordUrls = {},
        recordActions = {},
        bulkActions = {},
        recordVersions = {},
        toolbarStates = {},
        headerActions = [],
        url = '',
        queryProps = [],
        boardColumns,
        plannerRows,
        recordParents,
        savedViews,
        filterForms,
        filterIndicators,
        searchCapped = false,
        embedded,
        actions,
        header,
        headingEnd,
        expansion: drawExpansion,
        canExpand,
    }: ListProps & DataTableSlots & { client?: ClientTable } = $props();
    const id = $props.id();
    const panel = usePanel();
    const t = useTranslator();

    // An embedded table's reload brings its schema anew with its records.
    const resource = useKept(() => given);
    const schema = $derived(resource.current.table);
    const base = $derived(`${panel.current.path}/${resource.current.slug}`);
    const listBase = $derived(listUrl(panel.current.path, resource.current));
    // A relation manager's filters are its own, which its related resource's list may lack.
    const filtersUrl = $derived(embedded?.url || listBase);
    const isEmbedded = $derived(!!embedded);
    const phone = useIsBelow(() => 'sm');
    const narrow = $derived(phone.current || !!embedded?.isNarrow);
    const board = $derived(
        !embedded && query.layout === 'board' && boardColumns ? (schema.board ?? undefined) : undefined,
    );
    const calendar = $derived(query.layout === 'calendar' ? (schema.calendar ?? undefined) : undefined);
    const planner = $derived(query.layout === 'planner' && plannerRows ? (schema.planner ?? undefined) : undefined);
    const inDays = $derived(!!calendar || !!planner);
    const cards = $derived(!!board || showsCards(resource.current, narrow));
    // A client-side table sorts and searches in the browser, and a list that scrolls infinitely joins its pages.
    const infinite = $derived(!!schema.infiniteScroll && !embedded);
    // A reload of a list that joins its pages brings one of them alone, and a table on no page has no prop.
    const fileProps = $derived.by(() => {
        if (infinite || embedded?.source) return null;
        return embedded?.prop ? [embedded.prop] : RECORD_PROPS;
    });
    const expansion = useRowExpansion({
        id,
        get resource() {
            return resource.current;
        },
        get records() {
            return records;
        },
        get embedded() {
            return isEmbedded;
        },
        get isDrawn() {
            return !!drawExpansion;
        },
        canExpand: (record) => canExpand?.(record) !== false,
    });

    const chosen = $derived(chosenQuery(query, url, isEmbedded));
    const carried = $derived(embedded ? undefined : carriedList(resource.current, query));
    const rules = $derived(
        rowRules({
            resource: resource.current,
            records,
            can,
            recordUrls,
            recordActions,
            list: carried,
            bulkActions,
            base,
            panelPath: panel.current.path,
            embedded: embedded?.rows,
            editInModal,
            expands: expansion.expands,
        }),
    );
    const tableLayout = useTableLayout({
        get resource() {
            return resource.current;
        },
        get base() {
            return listBase;
        },
        get namespace() {
            return embedded?.namespace;
        },
        get narrow() {
            return narrow;
        },
        get expands() {
            return expansion.expands;
        },
    });
    const { setLayout } = tableLayout;

    // The render hooks of each row's actions share the actions' cell, whose column stays out while no row of the page has
    // anything to put in it.
    const hooksBefore = useRenderHook(() => 'tableRecordActionsBefore');
    const hooksAfter = useRenderHook(() => 'tableRecordActionsAfter');
    const hasRowHooks = $derived(hooksBefore.current.length + hooksAfter.current.length > 0);
    const showsActions = $derived.by(() => {
        if (records.data.length === 0) return false;
        if (hasRowHooks) return true;
        const actions = actionsOf(schema.recordActions);
        return records.data.some((record) => {
            const states = recordActions[rules.key(record)];
            return actions.some((action) => states?.[action.name]);
        });
    });
    const runner = useActionRunner(() => ({
        slug: resource.current.slug,
        resourceUrl: base,
        ...(!embedded && {
            deepLinks: schema.recordActions,
            uploads: { resource: resource.current.slug },
        }),
    }));

    // A reorderable table's rows move by their handles while the user reorders them, in the table's own order, which a
    // search, a filter or a sort ends.
    const reorderable = $derived(!!schema.reorderable && !embedded && !cards && !inDays);
    let reorderingOn = $state(false);
    const inTableOrder = $derived(listsTableOrder(query, schema));
    const tree = useRecordTree({
        get records() {
            return records;
        },
        get parents() {
            return !embedded && !board && !inDays && inTableOrder ? (recordParents ?? null) : null;
        },
        key: (record) => rules.key(record),
        get keyName() {
            return resource.current.recordRouteKeyName;
        },
    });
    const isInOrder = $derived(inTableOrder && (!schema.tree || !!tree.nesting));
    const canReorder = $derived(reorderable && isInOrder);
    const reordering = $derived(canReorder && reorderingOn);
    $effect.pre(() => {
        if (!canReorder) reorderingOn = false;
    });
    // The View page of the record that a row previews, in a modal, which stays mounted as it closes.
    let preview = $state<{ key: string; title?: string; open: boolean } | null>(null);
    function onPreview(key: string) {
        const row = listTable.shownRows.find(({ id }) => id === key);
        preview = { key, title: row && recordTitle(resource.current, row.original), open: true };
    }

    const views = $derived(embedded ? null : savedViews);
    const session = useListSession(() => ({
        resource: resource.current,
        base: listBase,
        query: chosen,
        records,
        searchCapped,
        hasDefaultView: !!views && opensDefaultView(views.views),
        queryProps,
        embedded,
        load: embedded?.source?.visit,
        loading: embedded?.source?.loading,
    }));
    const pending = useSnapshot(session, (snapshot) => snapshot.pending);
    const searched = useSnapshot(session, (snapshot) => snapshot.searched);
    const visiting = useSnapshot(session, (snapshot) => snapshot.loading);
    const loading = $derived(embedded?.source?.loading ?? visiting.current);
    const askedFilters = $derived(pending.current.filters ?? query.filters);
    const labels = useFilterLabels(() => ({
        filters: schema.filters,
        values: askedFilters,
        optionsUrl: filtersUrl,
    }));

    const pinning = $derived(tableLayout.columns.pinning);
    const listTable = useListTable(
        {
            get records() {
                return tree.ordered;
            },
            get query() {
                return query;
            },
            get groups() {
                return groups;
            },
        },
        {
            get resource() {
                return resource.current;
            },
            get sort() {
                return pending.current.sort ?? query.sort;
            },
            get infinite() {
                return infinite;
            },
            get rules() {
                return rules;
            },
            get expands() {
                return expansion.expands;
            },
            get layout() {
                return tableLayout.layout;
            },
            get columnPinning() {
                return pinning;
            },
            get reordering() {
                return reordering;
            },
            get open() {
                return tree.nesting?.open;
            },
            get showsActions() {
                return showsActions;
            },
            client: untrack(() => client),
            setLayout,
            sortBy: session.sort,
        },
    );
    const { table, isCollapsed, groupProps } = listTable;
    const clientSummaries = $derived(
        client?.summaries(
            schema.columns,
            records,
            listTable.rows.map((row) => row.original),
        ),
    );
    const pageSummaries = getContext<(() => FooterSummaries | null | undefined) | undefined>(SUMMARIES);
    setContext(SUMMARIES, () => (client ? clientSummaries : pageSummaries?.()));

    const selection = useSelection(() => ({
        query,
        rows: listTable.rows.filter((row) => rules.isSelectable(row.original)).map((row) => row.id),
        versions: recordVersions,
        held: embedded?.choosing?.held,
    }));
    let list = $state.raw<HTMLElement | null>(null);
    useMovedFocus(
        () => list,
        () => records,
    );
    const { rows: shared, stateOf } = useRowsContext(
        {
            get records() {
                return records;
            },
            get embedded() {
                return embedded;
            },
            get recordActions() {
                return recordActions;
            },
            get recordVersions() {
                return recordVersions;
            },
        },
        {
            get list() {
                return list;
            },
            get resource() {
                return resource.current;
            },
            get base() {
                return base;
            },
            get listBase() {
                return listBase;
            },
            get carried() {
                return carried;
            },
            get panelPath() {
                return panel.current.path;
            },
            get shownRows() {
                return listTable.shownRows;
            },
            get columns() {
                return tableLayout.columns;
            },
            get cards() {
                return cards;
            },
            get infinite() {
                return infinite;
            },
            get rules() {
                return rules;
            },
            get drawExpansion() {
                return drawExpansion;
            },
            get hasRowHooks() {
                return hasRowHooks;
            },
            get nesting() {
                return tree.nesting;
            },
            get treeColumn() {
                const { recordTitle: titled, title, shown } = tableLayout.columns;
                return titled ?? title ?? shown[0]?.name;
            },
            get reordering() {
                return reordering;
            },
            runner,
            selection,
            expansion,
            onPreview,
        },
    );
    setContext(ROWS, shared);
    setContext(RECORDS, () => records);

    const menuItems = (group: ActionGroup, { row: key, trigger }: MenuTarget) => {
        const row = listTable.shownRows.find((shown) => shown.id === key);
        return row && { ...shared.actionsOf(stateOf(row)), group, trigger };
    };

    const isCard = $derived(!embedded || !!embedded.isCard || !!embedded.isOnCard);
    // A table without its toolbar keeps the query that it came with, so its empty state offers no Reset.
    const toolbar = $derived(!embedded?.withoutToolbar);
    let place = $state.raw<HTMLElement | null>(null);
    const showsBar = $derived(toolbar && !reordering && (schema.toolbarActions.length > 0 || !!schema.selectable));
    setContext<SelectionPlace>(SELECTION_PLACE, {
        get element() {
            return place;
        },
        set element(element) {
            place = element;
        },
        get shows() {
            return showsBar;
        },
    });

    // The focus stays where it is, but in the bar, which goes with the selection.
    function clearSelection(fromBar: boolean) {
        if (!isSelecting(selection.getSnapshot())) return;
        const [selected] = selection.getSnapshot().keys;
        selection.clear();
        announce(t('table.selection.cleared'));
        if (!fromBar) return;
        const checkbox = list?.querySelector<HTMLElement>('[data-select-page]');
        if (checkbox) checkbox.focus();
        else focusList(list, selected);
    }
    useClearOnEscape(
        () => list,
        () => showsBar,
        () => clearSelection(!!place?.contains(document.activeElement)),
    );

    const narrowed = $derived(toolbar && isNarrowed(query, schema));
    const isBlank = $derived(!embedded && isBlankList(resource.current, records, query));
    const isBare = $derived(isBareList(resource.current, records, query));
    const toolbarResource = $derived(isBare ? withoutTools(resource.current) : resource.current);
    // Its own controls give way to the loading rows.
    const isEmpty = $derived(!loading && records?.data.length === 0);
    $effect.pre(() => {
        void isBare;
        void isEmpty;
        const held = document.activeElement;
        if (untrack(() => list)?.contains(held)) void tick().then(() => takeBackFocus(list, held));
    });
    const shown = $derived(shownTab(schema, query));
    const emptyTab = $derived(
        shown === shownTab(schema, { ...query, tab: null })
            ? undefined
            : schema.tabs?.find((tab) => tab.name === shown),
    );
    // The chips stay mounted once a filter filters the list, since one may be open as its last value goes.
    const isFiltered = $derived(schema.filters.some((filter) => query.filters[filter.name] !== undefined));
    let filtered = $state(untrack(() => isFiltered));
    $effect.pre(() => {
        if (isFiltered) filtered = true;
    });

    // The filters open behind a button, unless the table lays them out beside the list, which they then are once the list's
    // region is wide enough for both, from `besideFrom`'s container size. A list without its toolbar has none.
    const filtersLayout = $derived(schema.filtersLayout);
    const hasFilters = $derived(toolbar && toolbarResource.table.filters.length > 0);
    const beside = $derived(hasFilters ? besideFrom(filtersLayout) : null);
    const side = $derived(beside ? sidebarSide(filtersLayout) : null);
    const filters = $derived({
        table: toolbarResource.table,
        layout: filtersLayout,
        values: askedFilters,
        labels: labels.current,
        forms: filterForms ?? undefined,
        optionsUrl: filtersUrl,
        onApply: session.filter,
        onReset: session.reset,
    });
    // Filters laid out above the list stand between its toolbar and their chips.
    const chipsInToolbar = $derived(beside !== '3xl');
    const hasChips = $derived(toolbar && !isBare && filtered);
    const chips = $derived({
        filters: schema.filters,
        values: query.filters,
        labels: labels.current,
        forms: filterForms ?? undefined,
        indicators: filterIndicators ?? undefined,
        promoted: promotedFilters(schema),
        optionsUrl: filtersUrl,
        onChange: session.changeFilter,
        onReset: session.reset,
    });

    // The view that the list was last in, which a change of the list leaves the user in.
    let chosenView = $state<string>();
    const shownSaved = $derived(
        views
            ? shownView(views.views, { url, layout: tableLayout.layout, columns: schema.columns }, chosenView)
            : undefined,
    );
    $effect.pre(() => {
        if (shownSaved && !shownSaved.isEdited) chosenView = shownSaved.view.id;
    });
    const hasTabs = $derived(!!schema.tabs?.length);
    const viewsMenu = $derived(
        views &&
            (!isBare || views.views.length > 0) && {
                views,
                shown: shownSaved,
                url,
                base: listBase,
                layout: tableLayout.layout,
                onApply: session.open,
                onLayout: setLayout,
                variant: narrow ? ('outline' as const) : ('ghost' as const),
                // Its label ends at the edge of the tabs' row, which nothing follows it in.
                class: cn(narrow ? 'w-full justify-start' : hasTabs && '-me-2.5'),
            },
    );

    const createUrl = $derived(canCreate && !embedded && !editInModal ? `${base}/create` : null);
    const choosesMany = $derived(rules.selectable && embedded?.choosing?.multiple !== false);
    const body = $derived({
        cards,
        resource: resource.current,
        isEmpty: listTable.rows.length === 0,
        selectable: choosesMany,
        columns: tableLayout.columns.shown,
        linkColumn: tableLayout.columns.links[0],
        isBrief: embedded?.isNarrow,
        groupLevel: embedded || schema.heading ? levelUnder(embedded?.headingLevel ?? 'h2') : ('h2' as const),
        reordering: reordering ? { base, rules, versions: recordVersions } : undefined,
        records: { runs: listTable.runs, loading, stateOf, groupProps, isCollapsed },
        grid: {
            table,
            layout: tableLayout.layout,
            schemaColumns: tableLayout.schemaColumns,
            recordTitleColumn: tableLayout.columns.recordTitle,
            pinning,
            levels: (pending.current.sort ?? query.sort).length,
            rowIndexes: listTable.rowIndexes,
            nesting: tree.nesting,
        },
        emptyState: {
            narrowed,
            tab: emptyTab?.label,
            isBlank,
            canCreate: !!canCreate,
            isSimple: !!editInModal,
            headerActions,
            states: toolbarStates,
        },
    });
    // A board without records shows the empty state, a calendar its days and a planner its rows.
    const boardShown = $derived(
        !infinite && !inDays && board && boardColumns && listTable.rows.length > 0
            ? { board, columns: boardColumns }
            : undefined,
    );
    const calendarShown = $derived(infinite ? undefined : calendar);
    const plannerShown = $derived(!infinite && planner && plannerRows ? { planner, plannerRows } : undefined);
    const states = $derived(listTable.shownRows.map(stateOf));
    const strip = $derived(toolbar && (cards || inDays));
    const selectsPage = $derived(cards && !board && !inDays && listTable.rows.length > 0 && choosesMany);
</script>

{#snippet savedViewsMenu()}
    {#if viewsMenu}
        <Suspense>
            <SavedViewsMenu {...viewsMenu} />
            {#snippet fallback()}<Skeleton aria-hidden="true" class="h-8 w-28" />{/snippet}
        </Suspense>
    {/if}
{/snippet}

{#snippet panelOfFilters()}
    <Suspense>
        <FiltersPanel {...filters} />
        {#snippet fallback()}<Skeleton aria-hidden="true" class="h-16 w-full" />{/snippet}
    </Suspense>
{/snippet}

{#snippet filterChips()}
    <FilterIndicators {...chips} />
{/snippet}

{#snippet modals()}
    {#if !embedded}<ActionRunnerModal {runner} />{/if}
    {#if preview}
        <ViewModal
            bind:open={preview.open}
            resourceUrl={base}
            recordKey={preview.key}
            record={preview.title}
            finalFocus={() => null}
            onClosed={() => (preview = null)}
        />
    {/if}
{/snippet}

{#snippet listRows()}
    <ListRows {...body} onReset={session.reset} onTable={(element) => (tableLayout.table = element)} />
{/snippet}

<ListFrame
    bind:element={list}
    resource={resource.current}
    embedded={isEmbedded}
    {isCard}
    isFlush={embedded?.isOnCard}
    {narrow}
    headingLevel={embedded?.headingLevel}
    {headingEnd}
    savedViews={views}
    {url}
    tab={pending.current.tab ?? shown}
    {side}
    onLayout={setLayout}
    onTab={session.showTab}
    viewsMenu={!narrow && hasTabs && viewsMenu ? savedViewsMenu : undefined}
    sidebar={panelOfFilters}
    {modals}
>
    <ListCardBand>
        {@render header?.()}
        {#if !embedded && schema.locales}
            <Suspense>
                <ContentLocaleSwitcher
                    locales={schema.locales.available}
                    value={query.locale ?? schema.locales.active}
                    onChange={session.showLocale}
                />
                {#snippet fallback()}<Skeleton aria-hidden="true" class="h-7 w-48" />{/snippet}
            </Suspense>
        {/if}
        {#if toolbar}
            <ListToolbar
                resource={toolbarResource}
                base={listBase}
                {embedded}
                {infinite}
                scrolledOn={infinite && records.data.length > records.per_page}
                {narrow}
                {selection}
                {records}
                {query}
                {runner}
                {toolbarStates}
                {bulkActions}
                reorder={
                    reorderable && !isBare ? { reordering, inTableOrder: isInOrder, nested: !!tree.nesting } : undefined
                }
                filters={hasFilters ? filters : undefined}
                {beside}
                shownColumns={isBare ? [] : tableLayout.columns.shown}
                layout={tableLayout.layout}
                measure={tableLayout.widthOf}
                title={tableLayout.columns.title}
                searched={searched.current}
                onSearch={session.search}
                onSort={session.sort}
                onGroup={session.group}
                onListLayout={session.showLayout}
                onLayout={setLayout}
                onReorder={(on) => (reorderingOn = on)}
                onClear={() => clearSelection(true)}
                onDeselected={() => focusList(list)}
                {actions}
                viewsMenu={(narrow || !hasTabs) && viewsMenu ? savedViewsMenu : undefined}
                chips={chipsInToolbar && hasChips ? filterChips : undefined}
            />
        {/if}
        {#if beside === '3xl' && filtersLayout !== 'belowContent'}
            <div data-shown-from="3xl" class="@max-3xl/list:hidden">{@render panelOfFilters()}</div>
        {/if}
        {#if !chipsInToolbar && hasChips}{@render filterChips()}{/if}
        {#if !embedded?.source}
            <UnreadFilters filters={schema.filters} kept={query.filters} namespace={embedded?.namespace} />
        {/if}
    </ListCardBand>

    <FileProps value={fileProps}>
        <SharedTips>
            <SharedMenus groups={shared.menus}>
                {#if strip && !board}
                    <SelectionStrip sticky={!embedded?.choosing} selectPage={selectsPage ? selectPage : undefined} />
                {/if}
                {#if calendarShown}
                    <Suspense>
                        <DataTableCalendar
                            resource={resource.current}
                            {base}
                            panelPath={panel.current.path}
                            calendar={calendarShown}
                            {records}
                            {can}
                            {recordUrls}
                            list={carried}
                            query={chosen}
                            rows={states}
                            {loading}
                            {createUrl}
                            onVisit={session.visit}
                            {onPreview}
                        />
                        {#snippet fallback()}<Skeleton aria-hidden="true" class="h-[70svh]" />{/snippet}
                    </Suspense>
                {:else if plannerShown}
                    <Suspense>
                        <DataTablePlanner
                            {...plannerShown}
                            resource={resource.current}
                            {base}
                            panelPath={panel.current.path}
                            {records}
                            {can}
                            {recordUrls}
                            list={carried}
                            {query}
                            rows={states}
                            {loading}
                            {createUrl}
                            onVisit={session.visit}
                            {onPreview}
                        />
                        {#snippet fallback()}<Skeleton aria-hidden="true" class="h-[70svh]" />{/snippet}
                    </Suspense>
                {:else if boardShown}
                    <Suspense>
                        <DataTableBoard
                            {...boardShown}
                            isOnCard={isCard}
                            resource={resource.current}
                            {base}
                            {records}
                            {query}
                            cards={states}
                            shownColumns={tableLayout.columns.shown}
                            linkColumn={tableLayout.columns.links[0]}
                            {loading}
                            {narrow}
                            ordered={!!schema.reorderable && inTableOrder}
                            onVisit={session.visit}
                        />
                        {#snippet fallback()}
                            <CardsLoading label={t('table.loading', { label: resource.current.pluralModelLabel })} />
                        {/snippet}
                    </Suspense>
                {:else if infinite}
                    <!-- It comes with the table's own code: a lazy one would mount the rows again as it loaded, taking the
                    focus. -->
                    <DataTableScroll recordProps={RECORD_PROPS}>{@render listRows()}</DataTableScroll>
                {:else}
                    {@render listRows()}
                {/if}
                {#if strip && board}<SelectionStrip sticky={!embedded?.choosing} below />{/if}
                {#snippet items(group, target)}
                    {const row = $derived(menuItems(group, target))}
                    {#if row}<RowMenuItems {...row} />{/if}
                {/snippet}
            </SharedMenus>
        </SharedTips>
    </FileProps>

    {#if searchCapped}
        <ListCardBand>
            <p role="status" class="text-sm text-muted-foreground">{t('table.search_capped')}</p>
        </ListCardBand>
    {/if}

    {#if !embedded?.withoutPagination && !infinite && !board && !inDays}
        <DataTablePagination
            records={listTable.paged}
            resource={resource.current}
            {searchCapped}
            label={
                embedded
                    ? t('table.pagination.label_of', { table: schema.heading ?? resource.current.navigationLabel })
                    : t('table.pagination.label')
            }
            onChange={session.visit}
        />
    {/if}

    {#if beside && filtersLayout === 'belowContent'}
        <ListCardBand>
            <div data-shown-from="3xl" class="@max-3xl/list:hidden">{@render panelOfFilters()}</div>
        </ListCardBand>
    {/if}
</ListFrame>

{#snippet selectPage()}<SelectPageCheckbox />{/snippet}
