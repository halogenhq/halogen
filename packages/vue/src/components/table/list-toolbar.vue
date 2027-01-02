<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// The toolbar's actions and the selection's load apart from the list's own code, as the list shows.
const DataTableBulkBar = lazyPart(() => import('@/components/table/data-table-bulk-bar/data-table-bulk-bar.vue'));
const DataTableLive = lazyPart(() => import('@/components/table/data-table-live.vue'));
const DataTablePolling = lazyPart(() => import('@/components/table/data-table-polling.vue'));
// Only a list that promotes some of its filters shows them.
const PromotedFilters = lazyPart(() => import('@/components/filters/promoted-filters.vue'));
// Only a list with a board or a calendar shows it.
const ListLayoutSwitch = lazyPart(() => import('@/components/table/list-layout-switch.vue'));
</script>

<script setup lang="ts">
import { PauseIcon } from '@lucide/vue';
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
import { computed, inject, shallowRef, useTemplateRef, watch } from 'vue';
import type { ActionRunner } from '@/components/actions/action-runner';
import { FiltersTrigger } from '@/components/filters/filters-button';
import type { FiltersProps } from '@/components/filters/table-filters';
import { RenderHook } from '@/components/render-hook';
import PartSuspense from '@/components/suspense.vue';
import type { DisplayProps } from '@/components/table/data-table-display';
import type { EmbeddedTable } from '@/components/table/data-table-props';
import DisplayPopover from '@/components/table/display-popover.vue';
import ListSearch from '@/components/table/list-search.vue';
import { ReorderToggle } from '@/components/table/reorder-controls';
import { SELECTION_PLACE } from '@/components/table/selection-place';
import { Input } from '@/components/ui/input';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useAuth, usePanel } from '@/lib/panel-context';
import { useInlineChips } from '@/lib/use-inline-chips';
import { useIsLive } from '@/lib/use-polling';

const HIDDEN_FROM = { '3xl': '@3xl/list:hidden', '4xl': '@4xl/list:hidden' };

// How often a live list without an interval of its own polls while no socket reaches it, in milliseconds.
const LIVE_POLLING = 15_000;

// The list's toolbar holds the searches as the user types them, so that a keystroke draws it alone, not the rows.
const {
    resource,
    base,
    embedded,
    query,
    filters,
    beside,
    narrow,
    shownColumns,
    layout,
    measure,
    title,
    searched,
    ...on
} = defineProps<{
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
    runner: ActionRunner;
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
    hasViewsMenu: boolean;
    hasChips: boolean;
    // The searches that the inputs start from, which change only when something other than the inputs changes them.
    searched: Record<string, string>;
}>();
const emit = defineEmits<{
    search: [searches: Record<string, string>];
    sort: [sort: string | undefined];
    group: [group: SortLevel | null];
    listLayout: [layout: ListLayout | undefined];
    layout: [layout: TableLayout];
    reorder: [reordering: boolean];
    clear: [];
    deselected: [];
}>();
const slots = defineSlots<{
    // The embedding page's own actions for the table.
    actions?: () => unknown;
    // The saved views' menu, which a phone keeps under Display.
    viewsMenu?: () => unknown;
    // The applied filters' chips, on the toolbar's own line where they fit, and on one under it otherwise.
    chips?: () => unknown;
}>();
const panel = usePanel();
const auth = useAuth();
const t = useTranslator();
const bar = inject(SELECTION_PLACE);

const drafts = shallowRef(searched);
watch(
    () => searched,
    (next) => (drafts.value = next),
    { flush: 'sync' },
);
// The inputs search as the user types, once they have been still for the table's debounce, unless the table searches as
// an input loses the focus. The list skips the searches that it already shows.
const onBlur = computed(() => resource.table.searchOnBlur === true);
watch([drafts, onBlur, () => searchDebounce(resource.table)], ([typed, waits, debounce], _, onCleanup) => {
    if (waits) return;
    const timer = setTimeout(() => emit('search', typed), debounce);
    onCleanup(() => clearTimeout(timer));
});
const type = (name: string, value: string) => (drafts.value = { ...drafts.value, [name]: value });
const search = () => emit('search', drafts.value);
const committing = computed(() =>
    onBlur.value
        ? {
              onBlur: search,
              onKeydown: (event: KeyboardEvent) => event.key === 'Enter' && !isComposing(event) && search(),
          }
        : {},
);
// At once, since nothing more is coming.
function clearSearch() {
    type(LIST_SEARCH, '');
    search();
}

// A list that polls reloads its records alone, so its query, and with it the selection, stays. A live list refreshes
// as its records change, and polls while the socket that says so isn't open.
const live = computed(() => (embedded ? undefined : resource.table.live));
const isLive = useIsLive(LIST_PROPS);
const polling = computed(() =>
    isLive.value && !embedded ? undefined : (resource.table.pollingInterval ?? (live.value ? LIVE_POLLING : undefined)),
);
// The Display button holds the sort, the group and the columns.
// A calendar has its own order, and shows no column.
const inCalendar = computed(() => query.layout === 'calendar');
// A board's cards show the columns with a place on them, but for the one that its columns say.
const board = computed(() => (query.layout === 'board' ? resource.table.board : undefined));
const managesColumns = computed(
    () =>
        !inCalendar.value &&
        resource.table.columns.some(
            (column) => column.toggleable && (!board.value || (!!column.card && column.name !== board.value.column)),
        ),
);
const hasLayouts = computed(() => !embedded && !!(resource.table.board ?? resource.table.calendar));
const displaysMore = computed(
    () => (!query.layout && !!resource.table.groups?.length) || managesColumns.value || (narrow && on.hasViewsMenu),
);
const sorts = computed(() => !inCalendar.value && shownColumns.some((column) => column.sortable));
const promoted = computed(() => promotedFilters(resource.table));
const promotedBelow = computed(() => promoted.value.length > PROMOTED_BESIDE_SEARCH);
const inlineFrom = computed(() => filtersInlineFrom(resource.table, beside));
const columnSearches = computed(() => shownColumns.filter((column) => column.searchableIndividually));
const controls = computed(
    () =>
        resource.table.searchable ||
        (!!live.value && !live.value.auto && !!panel.value.broadcasting) ||
        (!!polling.value && !!resource.table.pollingToggle) ||
        !!on.reorder ||
        on.hasViewsMenu ||
        !!panel.value.renderHooks?.some(
            (item) => item.hook === 'tableToolbarStart' || item.hook === 'tableToolbarEnd',
        ) ||
        // Behind their button at every width, or with a filter or a chip on the row.
        (!!filters && (!beside || promoted.value.length > 0 || on.hasChips)),
);
// Where the headings give each order, a Display with nothing but the sort takes no row of its own.
const display = computed((): DisplayProps | undefined =>
    hasLayouts.value ||
    displaysMore.value ||
    (sorts.value && (controls.value || showsCards(resource, narrow) || !headingsSort(resource.table, shownColumns)))
        ? {
              table: resource.table,
              columns: shownColumns,
              sort: query.sort,
              onSort: (sort) => emit('sort', sort),
              listLayout: query.layout ?? undefined,
              hasLayouts: hasLayouts.value,
              onListLayout: (next) => emit('listLayout', next),
              group: query.group,
              onGroup: (group) => emit('group', group),
              columnManager: managesColumns.value
                  ? { layout, measure, title, onLayout: (next) => emit('layout', next) }
                  : undefined,
          }
        : undefined,
);
const hasControls = computed(() => controls.value || !!display.value);
// Where the row has something to show: an embedded table's actions stand above a narrow one, and filters laid out beside
// the list leave their button on a narrow one alone.
const until = () => (hasControls.value || slots.actions || !filters ? undefined : (beside ?? undefined));

const toolbar = useTemplateRef('toolbar');
const chipsPlace = useTemplateRef('chipsPlace');
useInlineChips(toolbar, chipsPlace, () => on.hasChips);
</script>

<template>
    <div v-if="embedded?.actionsAbove && $slots.actions" class="@xl/list:hidden"><slot name="actions" /></div>
    <div
        ref="toolbar"
        :class="
            cn(
                'group/toolbar grid min-w-0 grid-cols-[minmax(0,1fr)_auto] items-center @max-3xs/list:items-start data-with-actions:@max-xs/list:items-start gap-x-2 data-inline-chips:grid-cols-[minmax(0,auto)_minmax(0,1fr)_auto]',
                // A row with nothing to show takes no room, while it keeps the polling and the bulk actions mounted.
                !hasControls &&
                    !filters &&
                    (!$slots.actions ? 'hidden' : embedded?.actionsAbove && 'hidden @xl/list:grid'),
                until() && HIDDEN_FROM[until()!],
            )
        "
        :data-hidden-from="until()"
        :data-with-actions="($slots.actions && !embedded?.actionsAbove) || undefined"
    >
        <div
            class="flex min-h-8 min-w-0 items-center gap-2 @max-3xs/list:flex-wrap group-data-with-actions/toolbar:@max-xs/list:flex-wrap"
        >
            <RenderHook hook="tableToolbarStart" />
            <ListSearch
                v-if="resource.table.searchable"
                :model-value="drafts[LIST_SEARCH] ?? ''"
                :placeholder="searchPlaceholder(resource.table, t, panel.locale)"
                :has-shortcut="!embedded"
                v-bind="committing"
                @update:model-value="(value) => type(LIST_SEARCH, value)"
                @clear="clearSearch"
            />
            <div
                v-if="filters && promoted.length > 0 && !promotedBelow"
                class="hidden min-w-0 items-center gap-2 @3xl/list:flex"
            >
                <PartSuspense>
                    <PromotedFilters v-bind="filters" :filters="promoted" />
                    <template #fallback><Skeleton aria-hidden="true" class="h-8 w-24" /></template>
                </PartSuspense>
            </div>
            <div v-if="filters" :class="cn('flex flex-none', inlineFrom && HIDDEN_FROM[inlineFrom])">
                <FiltersTrigger v-bind="filters" :sheet="narrow" />
            </div>
            <!-- On every page, since a selection made on another page outlives this one's rows. -->
            <PartSuspense v-if="bar?.shows()">
                <DataTableBulkBar
                    :selection="selection"
                    :resource="resource"
                    :records="records"
                    :query="query"
                    :url="embedded?.url"
                    :runner="embedded?.runner ?? runner"
                    :states="toolbarStates"
                    :allowed="bulkActions"
                    :table-prop="embedded?.prop"
                    :offers-page="query.layout === 'board'"
                    @clear="emit('clear')"
                    @deselected="emit('deselected')"
                />
            </PartSuspense>
            <!-- On a wide row it grows from what it shows, so that its toolbar measures the row's room rather than its own width. On a narrow one it gives up its room before the search does. -->
            <div
                v-if="$slots.actions"
                :class="
                    cn(
                        'min-w-0 @xl/list:block @xl/list:flex-auto',
                        embedded?.actionsAbove
                            ? 'hidden'
                            : 'min-w-9 flex-[0_999_auto] @max-xl/list:pointer-coarse:min-w-11',
                    )
                "
            >
                <slot name="actions" />
            </div>
        </div>
        <div
            v-if="hasChips"
            ref="chipsPlace"
            class="min-w-0 not-group-data-inline-chips/toolbar:col-span-full not-group-data-inline-chips/toolbar:row-start-2"
        >
            <div
                class="w-fit max-w-full group-data-inline-chips/toolbar:w-max group-data-inline-chips/toolbar:max-w-none not-group-data-inline-chips/toolbar:*:mt-3"
            >
                <slot name="chips" />
            </div>
        </div>
        <div class="flex shrink-0 items-center gap-2">
            <PartSuspense v-if="live && panel.broadcasting">
                <DataTableLive
                    :resource="resource.slug"
                    :auto="!!live.auto"
                    :only="LIST_PROPS"
                    :reset="infinite ? RECORD_PROPS : undefined"
                />
            </PartSuspense>
            <PartSuspense v-if="polling">
                <DataTablePolling
                    :interval="polling"
                    :only="embedded ? [embedded.prop] : LIST_PROPS"
                    :reset="infinite ? RECORD_PROPS : undefined"
                    :toggle="!!resource.table.pollingToggle"
                    :storage-key="userStorageKey('polling', { auth, panel }, base)"
                    :held="scrolledOn"
                />
                <template v-if="resource.table.pollingToggle" #fallback>
                    <Button variant="outline" size="icon" aria-hidden="true" disabled>
                        <PauseIcon aria-hidden="true" />
                    </Button>
                </template>
            </PartSuspense>
            <ReorderToggle v-if="reorder" v-bind="reorder" @toggle="(next) => emit('reorder', next)" />
            <slot v-if="!narrow && hasViewsMenu" name="viewsMenu" />
            <div v-if="hasLayouts" class="hidden @2xl/list:block">
                <PartSuspense>
                    <ListLayoutSwitch
                        compact
                        :table="resource.table"
                        :layout="query.layout ?? undefined"
                        @layout="(next) => emit('listLayout', next)"
                    />
                    <template #fallback><Skeleton aria-hidden="true" class="h-8 w-20" /></template>
                </PartSuspense>
            </div>
            <!-- The toolbar's own switch leaves a button that holds nothing else empty. -->
            <DisplayPopover
                v-if="display"
                :display="display"
                :sheet="narrow"
                :class="cn(!displaysMore && !sorts && '@2xl/list:hidden')"
            >
                <template v-if="narrow && hasViewsMenu" #viewsMenu><slot name="viewsMenu" /></template>
            </DisplayPopover>
            <RenderHook hook="tableToolbarEnd" />
        </div>
    </div>

    <div v-if="filters && promotedBelow" class="hidden flex-wrap items-center gap-2 @3xl/list:flex">
        <PartSuspense>
            <PromotedFilters v-bind="filters" :filters="promoted" />
            <template #fallback><Skeleton aria-hidden="true" class="h-8 w-24" /></template>
        </PartSuspense>
    </div>

    <div v-if="columnSearches.length > 0" class="flex flex-wrap items-center gap-2">
        <Input
            v-for="column in columnSearches"
            :key="column.name"
            :model-value="drafts[column.name] ?? ''"
            v-bind="committing"
            :placeholder="t('table.search_column', { label: column.label })"
            :aria-label="t('table.search_column', { label: column.label })"
            maxlength="1000"
            class="max-w-48 min-w-0 flex-1 basis-32 text-ellipsis"
            @update:model-value="(value) => type(column.name, String(value ?? ''))"
        />
    </div>
</template>
