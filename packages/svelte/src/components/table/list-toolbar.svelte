<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // The toolbar's actions and the selection's load apart from the list's own code, as the list shows.
    const DataTableBulkBar = lazyPart(
        () => import('@/components/table/data-table-bulk-bar/data-table-bulk-bar.svelte'),
        'DataTableBulkBar',
    );
    const DataTableLive = lazyPart(() => import('@/components/table/data-table-live.svelte'), 'DataTableLive');
    const DataTablePolling = lazyPart(() => import('@/components/table/data-table-polling.svelte'), 'DataTablePolling');
    // Only a list that promotes some of its filters shows them.
    const PromotedFilters = lazyPart(() => import('@/components/filters/promoted-filters.svelte'), 'PromotedFilters');
    // Only a list with a board or a calendar shows it.
    const ListLayoutSwitch = lazyPart(() => import('@/components/table/list-layout-switch.svelte'), 'ListLayoutSwitch');

    const HIDDEN_FROM = { '3xl': '@3xl/list:hidden', '4xl': '@4xl/list:hidden' };

    // How often a live list without an interval of its own polls while no socket reaches it, in milliseconds.
    const LIVE_POLLING = 15_000;
</script>

<script lang="ts">
    import PauseIcon from '@lucide/svelte/icons/pause';
    import { Button } from '@/components/patterns/button';
    import {
        userStorageKey,
        type BulkActionNames,
        type Column,
        type ListLayout,
        type RecordActionState,
        type Records,
        type Resource,
        type SortLevel,
        type TableLayout,
        type TableQuery,
    } from '@halogenhq/core';
    import { filtersInlineFrom, PROMOTED_BESIDE_SEARCH, promotedFilters } from '@halogenhq/core/filters';
    import {
        LIST_PROPS,
        LIST_SEARCH,
        RECORD_PROPS,
        searchDebounce,
        searchPlaceholder,
        headingsSort,
        showsCards,
        type Selection,
    } from '@halogenhq/core/table';
    import { isComposing } from '@ui-sdk/core';
    import { getContext, type Snippet } from 'svelte';
    import type { RunnerState } from '@/components/actions/action-runner';
    import { FiltersTrigger } from '@/components/filters/filters-button';
    import type { FiltersProps } from '@/components/filters/table-filters';
    import { RenderHook } from '@/components/render-hook';
    import Suspense from '@/components/suspense.svelte';
    import type { DisplayProps } from '@/components/table/data-table-display';
    import type { EmbeddedTable } from '@/components/table/data-table-props';
    import DisplayPopover from '@/components/table/display-popover.svelte';
    import ListSearch from '@/components/table/list-search.svelte';
    import { ReorderToggle } from '@/components/table/reorder-controls';
    import { SELECTION_PLACE, type SelectionPlace } from '@/components/table/selection-place';
    import { Input } from '@/components/ui/input';
    import { Skeleton } from '@/components/ui/skeleton';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { useAuth, usePanel } from '@/lib/panel-context.svelte';
    import { useInlineChips } from '@/lib/use-inline-chips.svelte';
    import { useIsLive } from '@/lib/use-polling.svelte';

    // The list's toolbar holds the searches as the user types them, so that a keystroke draws it alone, not the rows.
    let {
        resource,
        base,
        embedded,
        infinite,
        scrolledOn,
        narrow,
        selection,
        records,
        query,
        runner,
        toolbarStates,
        bulkActions,
        reorder,
        filters,
        beside,
        shownColumns,
        layout,
        measure,
        title,
        searched,
        onSearch,
        onSort,
        onGroup,
        onListLayout,
        onLayout,
        onReorder,
        onClear,
        onDeselected,
        actions,
        viewsMenu,
        chips,
    }: {
        resource: Resource;
        base: string;
        embedded?: EmbeddedTable;
        infinite: boolean;
        // A list that scrolls infinitely polls while it shows its first page alone, which a reload replaces.
        scrolledOn: boolean;
        // A phone's window, where the filters and Display open as bottom sheets.
        narrow: boolean;
        // The selection bar's: the list's selection and what the bulk actions read of the page.
        selection: Selection;
        records: Records;
        query: TableQuery;
        runner: RunnerState;
        toolbarStates: Record<string, RecordActionState>;
        bulkActions: BulkActionNames;
        reorder?: { reordering: boolean; inTableOrder: boolean; nested: boolean };
        filters?: FiltersProps;
        // The list's region width from which the filters sit beside it rather than behind their button.
        beside: '3xl' | '4xl' | null;
        // What Display offers: the columns the viewer shows, whose sortable ones sort the list, and the layout they
        // manage.
        shownColumns: Column[];
        layout: TableLayout;
        measure: (id: string) => number | undefined;
        title: string | undefined;
        // The searches that the inputs start from, which change only when something other than the inputs changes them.
        searched: Record<string, string>;
        onSearch: (searches: Record<string, string>) => void;
        onSort: (sort: string | undefined) => void;
        onGroup: (group: SortLevel | null) => void;
        onListLayout: (layout: ListLayout | undefined) => void;
        onLayout: (layout: TableLayout) => void;
        onReorder: (reordering: boolean) => void;
        onClear: () => void;
        onDeselected: () => void;
        // The embedding page's own actions for the table.
        actions?: Snippet;
        // The saved views' menu, which a phone keeps under Display.
        viewsMenu?: Snippet;
        // The applied filters' chips, on the toolbar's own line where they fit, and on one under it otherwise.
        chips?: Snippet;
    } = $props();
    const panel = usePanel();
    const auth = useAuth();
    const t = useTranslator();
    const bar = getContext<SelectionPlace | undefined>(SELECTION_PLACE);

    let drafts = $derived(searched);
    // The inputs search as the user types, once they have been still for the table's debounce, unless the table searches
    // as an input loses the focus. The list skips the searches that it already shows.
    const onBlur = $derived(resource.table.searchOnBlur === true);
    const debounce = $derived(searchDebounce(resource.table));
    let isTyped = false;
    $effect(() => {
        const typed = drafts;
        const wait = debounce;
        if (onBlur || !isTyped) return;
        const timer = setTimeout(() => onSearch(typed), wait);
        return () => clearTimeout(timer);
    });
    function type(name: string, value: string) {
        isTyped = true;
        drafts = { ...drafts, [name]: value };
    }
    const search = () => onSearch(drafts);
    const committing = $derived(
        onBlur
            ? {
                  onblur: search,
                  onkeydown: (event: KeyboardEvent) => void (event.key === 'Enter' && !isComposing(event) && search()),
              }
            : {},
    );
    // At once, since nothing more is coming.
    function clearSearch() {
        type(LIST_SEARCH, '');
        search();
    }

    // A list that polls reloads its records alone, so its query, and with it the selection, stays. A live list
    // refreshes as its records change, and polls while the socket that says so isn't open.
    const live = $derived(embedded ? undefined : resource.table.live);
    const fed = useIsLive(() => LIST_PROPS);
    const polling = $derived(
        fed.current && !embedded ? undefined : (resource.table.pollingInterval ?? (live ? LIVE_POLLING : undefined)),
    );
    // The Display button holds the sort, the group and the columns.
    // A calendar has its own order, and shows no column.
    const inCalendar = $derived(query.layout === 'calendar');
    // A board's cards show the columns with a place on them, but for the one that its columns say.
    const board = $derived(query.layout === 'board' ? resource.table.board : undefined);
    const managesColumns = $derived(
        !inCalendar &&
            resource.table.columns.some(
                (column) => column.toggleable && (!board || (!!column.card && column.name !== board.column)),
            ),
    );
    const hasLayouts = $derived(!embedded && !!(resource.table.board ?? resource.table.calendar));
    const displaysMore = $derived(
        (!query.layout && !!resource.table.groups?.length) || managesColumns || (narrow && !!viewsMenu),
    );
    const sorts = $derived(!inCalendar && shownColumns.some((column) => column.sortable));
    const promoted = $derived(promotedFilters(resource.table));
    const promotedBelow = $derived(promoted.length > PROMOTED_BESIDE_SEARCH);
    const inlineFrom = $derived(filtersInlineFrom(resource.table, beside));
    const columnSearches = $derived(shownColumns.filter((column) => column.searchableIndividually));
    const controls = $derived(
        resource.table.searchable ||
            (!!live && !live.auto && !!panel.current.broadcasting) ||
            (!!polling && !!resource.table.pollingToggle) ||
            !!reorder ||
            !!viewsMenu ||
            !!panel.current.renderHooks?.some(
                (item) => item.hook === 'tableToolbarStart' || item.hook === 'tableToolbarEnd',
            ) ||
            // Behind their button at every width, or with a filter or a chip on the row.
            (!!filters && (!beside || promoted.length > 0 || !!chips)),
    );
    // Where the headings give each order, a Display with nothing but the sort takes no row of its own.
    const display = $derived<DisplayProps | undefined>(
        hasLayouts ||
            displaysMore ||
            (sorts && (controls || showsCards(resource, narrow) || !headingsSort(resource.table, shownColumns)))
            ? {
                  table: resource.table,
                  columns: shownColumns,
                  sort: query.sort,
                  onSort,
                  listLayout: query.layout ?? undefined,
                  hasLayouts,
                  onListLayout,
                  group: query.group,
                  onGroup,
                  columnManager: managesColumns ? { layout, measure, title, onLayout } : undefined,
              }
            : undefined,
    );
    const hasControls = $derived(controls || !!display);
    // Where the row has something to show: an embedded table's actions stand above a narrow one, and filters laid out
    // beside the list leave their button on a narrow one alone.
    const until = $derived(hasControls || actions || !filters ? undefined : (beside ?? undefined));

    let toolbar = $state<HTMLElement | null>(null);
    let chipsPlace = $state<HTMLElement | null>(null);
    useInlineChips(
        () => toolbar,
        () => chipsPlace,
        () => !!chips,
    );
</script>

{#snippet promotedButtons(filters: FiltersProps)}
    <Suspense>
        <PromotedFilters {...filters} filters={promoted} />
        {#snippet fallback()}<Skeleton aria-hidden="true" class="h-8 w-24" />{/snippet}
    </Suspense>
{/snippet}

{#if embedded?.actionsAbove && actions}<div class="@xl/list:hidden">{@render actions()}</div>{/if}
<div
    bind:this={toolbar}
    class={cn(
        'group/toolbar grid min-w-0 grid-cols-[minmax(0,1fr)_auto] items-center @max-3xs/list:items-start data-with-actions:@max-xs/list:items-start gap-x-2 data-inline-chips:grid-cols-[minmax(0,auto)_minmax(0,1fr)_auto]',
        // A row with nothing to show takes no room, while it keeps the polling and the bulk actions mounted.
        !hasControls && !filters && (!actions ? 'hidden' : embedded?.actionsAbove && 'hidden @xl/list:grid'),
        until && HIDDEN_FROM[until],
    )}
    data-hidden-from={until}
    data-with-actions={(actions && !embedded?.actionsAbove) || undefined}
>
    <div
        class="flex min-h-8 min-w-0 items-center gap-2 @max-3xs/list:flex-wrap group-data-with-actions/toolbar:@max-xs/list:flex-wrap"
    >
        <RenderHook hook="tableToolbarStart" />
        {#if resource.table.searchable}
            <ListSearch
                placeholder={searchPlaceholder(resource.table, t, panel.current.locale)}
                hasShortcut={!embedded}
                {...committing}
                bind:value={() => drafts[LIST_SEARCH] ?? '', (value) => type(LIST_SEARCH, value)}
                onClear={clearSearch}
            />
        {/if}
        {#if filters && promoted.length > 0 && !promotedBelow}
            <div class="hidden min-w-0 items-center gap-2 @3xl/list:flex">{@render promotedButtons(filters)}</div>
        {/if}
        {#if filters}
            <div class={cn('flex flex-none', inlineFrom && HIDDEN_FROM[inlineFrom])}>
                <FiltersTrigger {...filters} sheet={narrow} />
            </div>
        {/if}
        <!-- On every page, since a selection made on another page outlives this one's rows. -->
        {#if bar?.shows}
            <Suspense>
                <DataTableBulkBar
                    {selection}
                    {resource}
                    {records}
                    {query}
                    url={embedded?.url}
                    runner={embedded?.runner ?? runner}
                    states={toolbarStates}
                    allowed={bulkActions}
                    tableProp={embedded?.prop}
                    offersPage={query.layout === 'board'}
                    {onClear}
                    {onDeselected}
                />
            </Suspense>
        {/if}
        <!-- On a wide row it grows from what it shows, so that its toolbar measures the row's room rather than its own width. On a narrow one it gives up its room before the search does. -->
        {#if actions}
            <div
                class={cn(
                    'min-w-0 @xl/list:block @xl/list:flex-auto',
                    embedded?.actionsAbove
                        ? 'hidden'
                        : 'min-w-9 flex-[0_999_auto] @max-xl/list:pointer-coarse:min-w-11',
                )}
            >
                {@render actions()}
            </div>
        {/if}
    </div>
    {#if chips}
        <div
            bind:this={chipsPlace}
            class="min-w-0 not-group-data-inline-chips/toolbar:col-span-full not-group-data-inline-chips/toolbar:row-start-2"
        >
            <div
                class="w-fit max-w-full group-data-inline-chips/toolbar:w-max group-data-inline-chips/toolbar:max-w-none not-group-data-inline-chips/toolbar:*:mt-3"
            >
                {@render chips()}
            </div>
        </div>
    {/if}
    <div class="flex shrink-0 items-center gap-2">
        {#if live && panel.current.broadcasting}
            <Suspense>
                <DataTableLive
                    resource={resource.slug}
                    auto={!!live.auto}
                    only={LIST_PROPS}
                    reset={infinite ? RECORD_PROPS : undefined}
                />
            </Suspense>
        {/if}
        {#if polling}
            <Suspense>
                <DataTablePolling
                    interval={polling}
                    only={embedded ? [embedded.prop] : LIST_PROPS}
                    reset={infinite ? RECORD_PROPS : undefined}
                    toggle={!!resource.table.pollingToggle}
                    storageKey={userStorageKey('polling', { auth: auth.current, panel: panel.current }, base)}
                    held={scrolledOn}
                />
                {#snippet fallback()}
                    {#if resource.table.pollingToggle}
                        <Button variant="outline" size="icon" aria-hidden="true" disabled>
                            <PauseIcon aria-hidden="true" />
                        </Button>
                    {/if}
                {/snippet}
            </Suspense>
        {/if}
        {#if reorder}<ReorderToggle {...reorder} onToggle={onReorder} />{/if}
        {#if !narrow}{@render viewsMenu?.()}{/if}
        {#if hasLayouts}
            <div class="hidden @2xl/list:block">
                <Suspense>
                    <ListLayoutSwitch
                        compact
                        table={resource.table}
                        layout={query.layout ?? undefined}
                        onLayout={onListLayout}
                    />
                    {#snippet fallback()}<Skeleton aria-hidden="true" class="h-8 w-20" />{/snippet}
                </Suspense>
            </div>
        {/if}
        <!-- The toolbar's own switch leaves a button that holds nothing else empty. -->
        {#if display}
            <DisplayPopover
                {display}
                sheet={narrow}
                class={cn(!displaysMore && !sorts && '@2xl/list:hidden')}
                viewsMenu={narrow ? viewsMenu : undefined}
            />
        {/if}
        <RenderHook hook="tableToolbarEnd" />
    </div>
</div>

{#if filters && promotedBelow}
    <div class="hidden flex-wrap items-center gap-2 @3xl/list:flex">{@render promotedButtons(filters)}</div>
{/if}

{#if columnSearches.length > 0}
    <div class="flex flex-wrap items-center gap-2">
        {#each columnSearches as column (column.name)}
            <Input
                {...committing}
                placeholder={t('table.search_column', { label: column.label })}
                aria-label={t('table.search_column', { label: column.label })}
                maxlength={1000}
                class="max-w-48 min-w-0 flex-1 basis-32 text-ellipsis"
                bind:value={() => drafts[column.name] ?? '', (value) => type(column.name, String(value ?? ''))}
            />
        {/each}
    </div>
{/if}
