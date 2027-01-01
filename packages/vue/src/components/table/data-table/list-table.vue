<script lang="ts">
import FilterIndicators from '@/components/filters/filter-indicators.vue';
import UnreadFilters from '@/components/filters/unread-filters.vue';
import { lazyPart } from '@/lib/lazy';

// A list's filters above, below or in a sidebar load with the first list that has them there.
const FiltersPanel = lazyPart(() => import('@/components/filters/table-filters/filters-panel.vue'));
// A board's columns and the drag and drop of its cards.
const DataTableBoard = lazyPart(() => import('@/components/table/data-table-board/data-table-board.vue'));
// The saved views' menu loads with a list that keeps them.
const SavedViewsMenu = lazyPart(() => import('@/components/table/saved-views-menu/saved-views-menu.vue'));
// The calendar with its library and stylesheet.
const DataTableCalendar = lazyPart(() => import('@/components/table/data-table-calendar/data-table-calendar.vue'));
// The planner, with a library and a stylesheet of its own.
const DataTablePlanner = lazyPart(() => import('@/components/table/data-table-planner/data-table-planner.vue'));
// Only a list with translatable columns shows it.
const ContentLocaleSwitcher = lazyPart(() => import('@/components/form/content-locale-switcher.vue'));
</script>

<script setup lang="ts">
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
import { computed, inject, nextTick, provide, ref, shallowRef, watch, type ComponentPublicInstance } from 'vue';
import { SharedMenus, type MenuTarget } from '@/components/actions/action-group-menu';
import { useActionRunner } from '@/components/actions/action-runner';
import { RowMenuItems } from '@/components/actions/record-actions';
import ViewModal from '@/components/actions/view-modal.vue';
import { RECORDS } from '@/components/columns/text-column';
import FileProps from '@/components/files/file-props.vue';
import { SharedTips } from '@/components/patterns/tip';
import { useRenderHook } from '@/components/render-hook';
import PartSuspense from '@/components/suspense.vue';
import { ROWS, SelectPageCheckbox } from '@/components/table/data-table-cells';
import DataTablePagination from '@/components/table/data-table-pagination/data-table-pagination.vue';
import type { DataTableSlots, ListProps } from '@/components/table/data-table-props';
import DataTableScroll from '@/components/table/data-table-scroll.vue';
import { SUMMARIES } from '@/components/table/late-props';
import { CardsLoading } from '@/components/table/list-cards';
import { ListCardBand, ListFrame } from '@/components/table/list-frame';
import ListRows from '@/components/table/list-rows.vue';
import ListToolbar from '@/components/table/list-toolbar.vue';
import { SELECTION_PLACE } from '@/components/table/selection-place';
import SelectionStrip from '@/components/table/selection-strip.vue';
import { useListTable } from '@/components/table/use-list-table';
import { useRecordTree } from '@/components/table/use-record-tree';
import { useRowExpansion } from '@/components/table/use-row-expansion';
import { useRowsContext } from '@/components/table/use-rows-context';
import { useTableLayout } from '@/components/table/use-table-layout';
import { Skeleton } from '@/components/ui/skeleton';
import { Bare } from '@/lib/bare';
import { cn } from '@/lib/cn';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import type { ClientTable } from '@/lib/table-features';
import { useIsBelow } from '@/lib/use-breakpoint';
import { useFilterLabels } from '@/lib/use-filter-labels';
import { useKept } from '@/lib/use-kept';
import { useListSession } from '@/lib/use-list-session';
import { useClearOnEscape, useSelection } from '@/lib/use-selection';
import { useSnapshot } from '@/lib/use-snapshot';

const props = withDefaults(defineProps<ListProps & { client?: ClientTable }>(), {
    recordUrls: () => ({}),
    recordActions: () => ({}),
    bulkActions: () => ({}),
    recordVersions: () => ({}),
    toolbarStates: () => ({}),
    headerActions: () => [],
    url: '',
    queryProps: () => [],
});
const slots = defineSlots<DataTableSlots>();
const panel = usePanel();
const t = useTranslator();

// An embedded table's reload brings its schema anew with its records.
const resource = useKept(() => props.resource);
const schema = computed(() => resource.value.table);
const base = computed(() => `${panel.value.path}/${resource.value.slug}`);
const listBase = computed(() => listUrl(panel.value.path, resource.value));
// A relation manager's filters are its own, which its related resource's list may lack.
const filtersUrl = computed(() => props.embedded?.url || listBase.value);
const isEmbedded = computed(() => !!props.embedded);
const phone = useIsBelow('sm');
const narrow = computed(() => phone.value || !!props.embedded?.isNarrow);
const board = computed(() =>
    !props.embedded && props.query.layout === 'board' && props.boardColumns
        ? (schema.value.board ?? undefined)
        : undefined,
);
const calendar = computed(() => (props.query.layout === 'calendar' ? (schema.value.calendar ?? undefined) : undefined));
const planner = computed(() =>
    props.query.layout === 'planner' && props.plannerRows ? (schema.value.planner ?? undefined) : undefined,
);
const inDays = computed(() => !!calendar.value || !!planner.value);
const cards = computed(() => !!board.value || showsCards(resource.value, narrow.value));
// A client-side table sorts and searches in the browser, and a list that scrolls infinitely joins its pages.
const infinite = computed(() => !!schema.value.infiniteScroll && !props.embedded);
// A reload of a list that joins its pages brings one of them alone, and a table on no page has no prop.
const fileProps = computed(() => {
    if (infinite.value || props.embedded?.source) return null;
    return props.embedded?.prop ? [props.embedded.prop] : RECORD_PROPS;
});
const expansion = useRowExpansion({
    resource,
    records: () => props.records,
    embedded: () => isEmbedded.value,
    isDrawn: !!slots.expansion,
    canExpand: (record) => props.canExpand?.(record) !== false,
});

const chosen = computed(() => chosenQuery(props.query, props.url, isEmbedded.value));
const carried = computed(() => (props.embedded ? undefined : carriedList(resource.value, props.query)));
const rules = computed(() =>
    rowRules({
        resource: resource.value,
        records: props.records,
        can: props.can,
        recordUrls: props.recordUrls,
        recordActions: props.recordActions,
        list: carried.value,
        bulkActions: props.bulkActions,
        base: base.value,
        panelPath: panel.value.path,
        embedded: props.embedded?.rows,
        editInModal: props.editInModal,
        expands: expansion.expands.value,
    }),
);
const { layout, setLayout, schemaColumns, columns, tableElement, widthOf } = useTableLayout({
    resource,
    base: listBase,
    namespace: () => props.embedded?.namespace,
    narrow,
    expands: expansion.expands,
});

// The render hooks of each row's actions share the actions' cell, whose column stays out while no row of the page has
// anything to put in it.
const hooksBefore = useRenderHook('tableRecordActionsBefore');
const hooksAfter = useRenderHook('tableRecordActionsAfter');
const hasRowHooks = computed(() => hooksBefore.value.length + hooksAfter.value.length > 0);
const showsActions = computed(() => {
    if (props.records.data.length === 0) return false;
    if (hasRowHooks.value) return true;
    const actions = actionsOf(schema.value.recordActions);
    return props.records.data.some((record) => {
        const states = props.recordActions[rules.value.key(record)];
        return actions.some((action) => states?.[action.name]);
    });
});
const runner = useActionRunner(() => ({
    slug: resource.value.slug,
    resourceUrl: base.value,
    ...(!props.embedded && {
        deepLinks: schema.value.recordActions,
        uploads: { resource: resource.value.slug },
    }),
}));

// A reorderable table's rows move by their handles while the user reorders them, in the table's own order, which a
// search, a filter or a sort ends.
const reorderable = computed(() => !!schema.value.reorderable && !props.embedded && !cards.value && !inDays.value);
const reorderingOn = ref(false);
const inTableOrder = computed(() => listsTableOrder(props.query, schema.value));
const { ordered, nesting } = useRecordTree({
    records: () => props.records,
    parents: () =>
        !props.embedded && !board.value && !inDays.value && inTableOrder.value ? (props.recordParents ?? null) : null,
    key: (record) => rules.value.key(record),
    keyName: () => resource.value.recordRouteKeyName,
});
const isInOrder = computed(() => inTableOrder.value && (!schema.value.tree || !!nesting.value));
const canReorder = computed(() => reorderable.value && isInOrder.value);
const reordering = computed(() => canReorder.value && reorderingOn.value);
watch(canReorder, (can) => {
    if (!can) reorderingOn.value = false;
});
// The View page of the record that a row previews, in a modal, which stays mounted as it closes.
const preview = ref<{ key: string; title?: string; open: boolean } | null>(null);
function onPreview(key: string) {
    const row = shownRows.value.find(({ id }) => id === key);
    preview.value = { key, title: row && recordTitle(resource.value, row.original), open: true };
}

const views = computed(() => (props.embedded ? null : props.savedViews));
const session = useListSession(() => ({
    resource: resource.value,
    base: listBase.value,
    query: chosen.value,
    records: props.records,
    searchCapped: props.searchCapped,
    hasDefaultView: !!views.value && opensDefaultView(views.value.views),
    queryProps: props.queryProps,
    embedded: props.embedded,
    load: props.embedded?.source?.visit,
    loading: props.embedded?.source?.loading,
}));
const pending = useSnapshot(session, (snapshot) => snapshot.pending);
const searched = useSnapshot(session, (snapshot) => snapshot.searched);
const visiting = useSnapshot(session, (snapshot) => snapshot.loading);
const loading = computed(() => props.embedded?.source?.loading ?? visiting.value);
const askedFilters = computed(() => pending.value.filters ?? props.query.filters);
const labels = useFilterLabels(() => ({
    filters: schema.value.filters,
    values: askedFilters.value,
    optionsUrl: filtersUrl.value,
}));

const pinning = computed(() => columns.value.pinning);
const { table, rows, paged, runs, shownRows, rowIndexes, isCollapsed, groupProps } = useListTable(props, {
    resource,
    sort: () => pending.value.sort ?? props.query.sort,

    client: props.client,
    records: ordered,
    infinite,
    rules,
    expands: expansion.expands,
    layout,
    setLayout,
    columnPinning: pinning,
    reordering,
    open: computed(() => nesting.value?.open),
    showsActions,
    sortBy: session.sort,
});
const clientSummaries = computed(() =>
    props.client?.summaries(
        schema.value.columns,
        props.records,
        rows.value.map((row) => row.original),
    ),
);
const pageSummaries = inject(SUMMARIES, () => undefined);
provide(SUMMARIES, () => (props.client ? clientSummaries.value : pageSummaries()));

const selection = useSelection(() => ({
    query: props.query,
    rows: rows.value.filter((row) => rules.value.isSelectable(row.original)).map((row) => row.id),
    versions: props.recordVersions,
    held: props.embedded?.choosing?.held,
}));
const list = shallowRef<HTMLElement | null>(null);
const setList = (drawn: ComponentPublicInstance | Element | null) => (list.value = elementOf(drawn));
const { rows: shared, stateOf } = useRowsContext(props, {
    list,
    resource,
    base,
    listBase,
    carried,
    panelPath: () => panel.value.path,
    runner,
    selection,
    shownRows,
    columns,
    cards,
    infinite,
    rules,
    expansion,
    drawExpansion: slots.expansion,
    hasRowHooks,
    nesting,
    treeColumn: computed(() => columns.value.recordTitle ?? columns.value.title ?? columns.value.shown[0]?.name),
    reordering,
    onPreview,
});
provide(ROWS, shared);
provide(RECORDS, () => props.records);

const menuItems = (group: ActionGroup, { row: key, trigger }: MenuTarget) => {
    const row = shownRows.value.find((shown) => shown.id === key);
    return row && { ...shared.actionsOf(stateOf(row)), group, trigger };
};

const isCard = computed(() => !props.embedded || !!props.embedded.isCard || !!props.embedded.isOnCard);
// A table without its toolbar keeps the query that it came with, so its empty state offers no Reset.
const toolbar = computed(() => !props.embedded?.withoutToolbar);
const place = shallowRef<HTMLElement | null>(null);
const showsBar = computed(
    () => toolbar.value && !reordering.value && (schema.value.toolbarActions.length > 0 || !!schema.value.selectable),
);
provide(SELECTION_PLACE, { place, shows: () => showsBar.value });

// The focus stays where it is, but in the bar, which goes with the selection.
function clearSelection(fromBar: boolean) {
    if (!isSelecting(selection.getSnapshot())) return;
    const [selected] = selection.getSnapshot().keys;
    selection.clear();
    announce(t('table.selection.cleared'));
    if (!fromBar) return;
    const checkbox = list.value?.querySelector<HTMLElement>('[data-select-page]');
    if (checkbox) checkbox.focus();
    else focusList(list.value, selected);
}
useClearOnEscape(list, showsBar, () => clearSelection(!!place.value?.contains(document.activeElement)));

const narrowed = computed(() => toolbar.value && isNarrowed(props.query, schema.value));
const isBlank = computed(() => !props.embedded && isBlankList(resource.value, props.records, props.query));
const isBare = computed(() => isBareList(resource.value, props.records, props.query));
const toolbarResource = computed(() => (isBare.value ? withoutTools(resource.value) : resource.value));
// Its own controls give way to the loading rows.
const isEmpty = computed(() => !loading.value && props.records?.data.length === 0);
watch([isBare, isEmpty], () => {
    const held = document.activeElement;
    if (list.value?.contains(held)) void nextTick(() => takeBackFocus(list.value, held));
});
const shown = computed(() => shownTab(schema.value, props.query));
const emptyTab = computed(() =>
    shown.value === shownTab(schema.value, { ...props.query, tab: null })
        ? undefined
        : schema.value.tabs?.find((tab) => tab.name === shown.value),
);
// The chips stay mounted once a filter filters the list, since one may be open as its last value goes.
const isFiltered = computed(() =>
    schema.value.filters.some((filter) => props.query.filters[filter.name] !== undefined),
);
const filtered = ref(isFiltered.value);
watch(isFiltered, (now) => {
    if (now) filtered.value = true;
});

// The filters open behind a button, unless the table lays them out beside the list, which they then are once the list's
// region is wide enough for both, from `besideFrom`'s container size. A list without its toolbar has none.
const filtersLayout = computed(() => schema.value.filtersLayout);
const hasFilters = computed(() => toolbar.value && toolbarResource.value.table.filters.length > 0);
const beside = computed(() => (hasFilters.value ? besideFrom(filtersLayout.value) : null));
const side = computed(() => (beside.value ? sidebarSide(filtersLayout.value) : null));
const filters = computed(() => ({
    table: toolbarResource.value.table,
    layout: filtersLayout.value,
    values: askedFilters.value,
    labels: labels.value,
    forms: props.filterForms ?? undefined,
    optionsUrl: filtersUrl.value,
    onApply: session.filter,
    onReset: session.reset,
}));
// Filters laid out above the list stand between its toolbar and their chips.
const chipsInToolbar = computed(() => beside.value !== '3xl');
const hasChips = computed(() => toolbar.value && !isBare.value && filtered.value);
const chips = computed(() => ({
    filters: schema.value.filters,
    values: props.query.filters,
    labels: labels.value,
    forms: props.filterForms ?? undefined,
    indicators: props.filterIndicators ?? undefined,
    promoted: promotedFilters(schema.value),
    optionsUrl: filtersUrl.value,
    onChange: session.changeFilter,
    onReset: session.reset,
}));

// The view that the list was last in, which a change of the list leaves the user in.
const chosenView = ref<string>();
const shownSaved = computed(() =>
    views.value
        ? shownView(
              views.value.views,
              { url: props.url, layout: layout.value, columns: schema.value.columns },
              chosenView.value,
          )
        : undefined,
);
watch(
    shownSaved,
    (saved) => {
        if (saved && !saved.isEdited) chosenView.value = saved.view.id;
    },
    { immediate: true },
);
const hasTabs = computed(() => !!schema.value.tabs?.length);
const viewsMenu = computed(
    () =>
        views.value &&
        (!isBare.value || views.value.views.length > 0) && {
            views: views.value,
            shown: shownSaved.value,
            url: props.url,
            base: listBase.value,
            layout: layout.value,
            onApply: session.open,
            onLayout: setLayout,
            variant: narrow.value ? ('outline' as const) : ('ghost' as const),
            // Its label ends at the edge of the tabs' row, which nothing follows it in.
            class: cn(narrow.value ? 'w-full justify-start' : hasTabs.value && '-me-2.5'),
        },
);

const createUrl = computed(() =>
    props.canCreate && !props.embedded && !props.editInModal ? `${base.value}/create` : null,
);
const choosesMany = computed(() => rules.value.selectable && props.embedded?.choosing?.multiple !== false);
const body = computed(() => ({
    cards: cards.value,
    resource: resource.value,
    isEmpty: rows.value.length === 0,
    selectable: choosesMany.value,
    columns: columns.value.shown,
    linkColumn: columns.value.links[0],
    isBrief: props.embedded?.isNarrow,
    groupLevel:
        props.embedded || schema.value.heading ? levelUnder(props.embedded?.headingLevel ?? 'h2') : ('h2' as const),
    reordering: reordering.value ? { base: base.value, rules: rules.value, versions: props.recordVersions } : undefined,
    records: { runs: runs.value, loading: loading.value, stateOf, groupProps, isCollapsed },
    grid: {
        table,
        layout: layout.value,
        schemaColumns: schemaColumns.value,
        recordTitleColumn: columns.value.recordTitle,
        pinning: pinning.value,
        levels: (pending.value.sort ?? props.query.sort).length,
        rowIndexes: rowIndexes.value,
        nesting: nesting.value,
    },
    emptyState: {
        narrowed: narrowed.value,
        tab: emptyTab.value?.label,
        isBlank: isBlank.value,
        canCreate: !!props.canCreate,
        isSimple: !!props.editInModal,
        headerActions: props.headerActions,
        states: props.toolbarStates,
    },
}));
// The scroll comes with the table's own code: a lazy one would mount the rows again as it loaded, taking the focus.
const scroll = computed(() => (infinite.value ? DataTableScroll : Bare));
// A board without records shows the empty state, a calendar its days and a planner its rows.
const boardShown = computed(() =>
    !infinite.value && !inDays.value && board.value && props.boardColumns && rows.value.length > 0
        ? { board: board.value, columns: props.boardColumns }
        : undefined,
);
const calendarShown = computed(() => (infinite.value ? undefined : calendar.value));
const plannerShown = computed(() =>
    !infinite.value && planner.value && props.plannerRows
        ? { planner: planner.value, plannerRows: props.plannerRows }
        : undefined,
);
const states = computed(() => shownRows.value.map(stateOf));
const strip = computed(() => toolbar.value && (cards.value || inDays.value));
const selectsPage = computed(
    () => cards.value && !board.value && !inDays.value && rows.value.length > 0 && choosesMany.value,
);
</script>

<template>
    <ListFrame
        :ref="setList"
        :resource="resource"
        :embedded="isEmbedded"
        :is-card="isCard"
        :is-flush="embedded?.isOnCard"
        :narrow="narrow"
        :heading-level="embedded?.headingLevel"
        :saved-views="views"
        :url="url"
        :tab="pending.tab ?? shown"
        :side="side"
        @layout="setLayout"
        @tab="session.showTab"
    >
        <template v-if="!narrow && hasTabs && viewsMenu" #viewsMenu>
            <PartSuspense>
                <SavedViewsMenu v-bind="viewsMenu" />
                <template #fallback><Skeleton aria-hidden="true" class="h-8 w-28" /></template>
            </PartSuspense>
        </template>
        <template v-if="$slots.headingEnd" #headingEnd><slot name="headingEnd" /></template>
        <template v-if="side" #sidebar>
            <PartSuspense>
                <FiltersPanel v-bind="filters" />
                <template #fallback><Skeleton aria-hidden="true" class="h-16 w-full" /></template>
            </PartSuspense>
        </template>
        <template #modals>
            <component :is="runner.modal" v-if="!embedded" />
            <ViewModal
                v-if="preview"
                v-model:open="preview.open"
                :resource-url="base"
                :record-key="preview.key"
                :record="preview.title"
                :final-focus="() => null"
                @closed="preview = null"
            />
        </template>

        <ListCardBand>
            <slot name="header" />
            <PartSuspense v-if="!embedded && schema.locales">
                <ContentLocaleSwitcher
                    :locales="schema.locales.available"
                    :value="query.locale ?? schema.locales.active"
                    @change="session.showLocale"
                />
                <template #fallback><Skeleton aria-hidden="true" class="h-7 w-48" /></template>
            </PartSuspense>
            <ListToolbar
                v-if="toolbar"
                :resource="toolbarResource"
                :base="listBase"
                :embedded="embedded"
                :infinite="infinite"
                :scrolled-on="infinite && records.data.length > records.per_page"
                :narrow="narrow"
                :selection="selection"
                :records="records"
                :query="query"
                :runner="runner"
                :toolbar-states="toolbarStates"
                :bulk-actions="bulkActions"
                :reorder="
                    reorderable && !isBare ? { reordering, inTableOrder: isInOrder, nested: !!nesting } : undefined
                "
                :filters="hasFilters ? filters : undefined"
                :beside="beside"
                :shown-columns="isBare ? [] : columns.shown"
                :layout="layout"
                :measure="widthOf"
                :title="columns.title"
                :has-chips="chipsInToolbar && hasChips"
                :has-views-menu="(narrow || !hasTabs) && !!viewsMenu"
                :searched="searched"
                @search="session.search"
                @sort="session.sort"
                @group="session.group"
                @list-layout="session.showLayout"
                @layout="setLayout"
                @reorder="(on) => (reorderingOn = on)"
                @clear="clearSelection(true)"
                @deselected="focusList(list)"
            >
                <template v-if="$slots.actions" #actions><slot name="actions" /></template>
                <template #viewsMenu>
                    <PartSuspense v-if="viewsMenu">
                        <SavedViewsMenu v-bind="viewsMenu" />
                        <template #fallback><Skeleton aria-hidden="true" class="h-8 w-28" /></template>
                    </PartSuspense>
                </template>
                <template #chips>
                    <FilterIndicators v-bind="chips" />
                </template>
            </ListToolbar>

            <div
                v-if="beside === '3xl' && filtersLayout !== 'belowContent'"
                data-shown-from="3xl"
                class="@max-3xl/list:hidden"
            >
                <PartSuspense>
                    <FiltersPanel v-bind="filters" />
                    <template #fallback><Skeleton aria-hidden="true" class="h-16 w-full" /></template>
                </PartSuspense>
            </div>

            <FilterIndicators v-if="!chipsInToolbar && hasChips" v-bind="chips" />
            <UnreadFilters
                v-if="!embedded?.source"
                :filters="schema.filters"
                :kept="query.filters"
                :namespace="embedded?.namespace"
            />
        </ListCardBand>

        <FileProps :value="fileProps">
            <SharedTips>
                <SharedMenus :groups="shared.menus">
                    <SelectionStrip v-if="strip && !board" :sticky="!embedded?.choosing">
                        <template v-if="selectsPage" #selectPage><SelectPageCheckbox /></template>
                    </SelectionStrip>
                    <PartSuspense v-if="calendarShown">
                        <DataTableCalendar
                            :resource="resource"
                            :base="base"
                            :panel-path="panel.path"
                            :calendar="calendarShown"
                            :records="records"
                            :can="can"
                            :record-urls="recordUrls"
                            :list="carried"
                            :query="chosen"
                            :rows="states"
                            :loading="loading"
                            :create-url="createUrl"
                            @visit="session.visit"
                            @preview="onPreview"
                        />
                        <template #fallback><Skeleton aria-hidden="true" class="h-[70svh]" /></template>
                    </PartSuspense>
                    <PartSuspense v-else-if="plannerShown">
                        <DataTablePlanner
                            v-bind="plannerShown"
                            :resource="resource"
                            :base="base"
                            :panel-path="panel.path"
                            :records="records"
                            :can="can"
                            :record-urls="recordUrls"
                            :list="carried"
                            :query="query"
                            :rows="states"
                            :loading="loading"
                            :create-url="createUrl"
                            @visit="session.visit"
                            @preview="onPreview"
                        />
                        <template #fallback><Skeleton aria-hidden="true" class="h-[70svh]" /></template>
                    </PartSuspense>
                    <PartSuspense v-else-if="boardShown">
                        <DataTableBoard
                            v-bind="boardShown"
                            :is-on-card="isCard"
                            :resource="resource"
                            :base="base"
                            :records="records"
                            :query="query"
                            :cards="states"
                            :shown-columns="columns.shown"
                            :link-column="columns.links[0]"
                            :loading="loading"
                            :narrow="narrow"
                            :ordered="!!schema.reorderable && inTableOrder"
                            @visit="session.visit"
                        />
                        <template #fallback>
                            <CardsLoading :label="t('table.loading', { label: resource.pluralModelLabel })" />
                        </template>
                    </PartSuspense>
                    <component :is="scroll" v-else v-bind="infinite ? { props: RECORD_PROPS } : {}">
                        <ListRows v-bind="body" @reset="session.reset" @table="(element) => (tableElement = element)" />
                    </component>
                    <SelectionStrip v-if="strip && board" :sticky="!embedded?.choosing" below />
                    <template #items="{ group, target }">
                        <RowMenuItems v-if="menuItems(group, target)" v-bind="menuItems(group, target)!" />
                    </template>
                </SharedMenus>
            </SharedTips>
        </FileProps>

        <ListCardBand v-if="searchCapped">
            <p role="status" class="text-sm text-muted-foreground">{{ t('table.search_capped') }}</p>
        </ListCardBand>

        <DataTablePagination
            v-if="!embedded?.withoutPagination && !infinite && !board && !inDays"
            :records="paged"
            :resource="resource"
            :search-capped="searchCapped"
            :label="
                embedded
                    ? t('table.pagination.label_of', { table: schema.heading ?? resource.navigationLabel })
                    : t('table.pagination.label')
            "
            @change="session.visit"
        />

        <ListCardBand v-if="beside && filtersLayout === 'belowContent'">
            <div data-shown-from="3xl" class="@max-3xl/list:hidden">
                <PartSuspense>
                    <FiltersPanel v-bind="filters" />
                    <template #fallback><Skeleton aria-hidden="true" class="h-16 w-full" /></template>
                </PartSuspense>
            </div>
        </ListCardBand>
    </ListFrame>
</template>
