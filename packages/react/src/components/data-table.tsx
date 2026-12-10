import {
    COLOR_CLASSES,
    colorClass,
    defaultLayout,
    isSafeUrl,
    linkCacheTags,
    MAX_COLUMN_WIDTH,
    MIN_COLUMN_WIDTH,
    orderedColumns,
    readLayout,
    readStorage,
    recordCacheTag,
    recordKey,
    recordTitle,
    recordUrl,
    removeStorage,
    resourceCacheTag,
    userStorageKey,
    writeLayout,
    writeStorage,
    type ActionItem,
    type Alignment,
    type ContainerSize,
    type BulkActionNames,
    type Color,
    type RecordVersions,
    type Column,
    type ColumnGroup,
    type Filter,
    type FilterIndicator,
    type FilterValue,
    type RecordAbilities,
    type RecordAbility,
    type RecordActionState,
    type RecordActionStates,
    type RecordGroup,
    type Records,
    type RecordUrls,
    type Resource,
    type ResourceRecord,
    type SavedViews,
    type TableQuery,
    type VerticalAlignment,
} from '@halogenhq/core';
import {
    cappedTotal,
    defaultLevels,
    groupId,
    groupParam,
    groupRows,
    groupTitle,
    joinGroups,
    MAX_SORT_LEVELS,
    searchDebounce,
    searchPlaceholder,
    shownRecords,
    sortLevels,
    sortParam,
    withoutCarriedTotal,
} from '@halogenhq/core/table';
import { besideFrom, sidebarSide } from '@halogenhq/core/filters';
import { Link, router, usePage } from '@inertiajs/react';
import { cn } from 'cn';
import {
    createColumnHelper,
    functionalUpdate,
    useTable,
    type Column as TanStackColumn,
    type SortingState,
} from '@tanstack/react-table';
import { ArrowDownIcon, ArrowUpDownIcon, ArrowUpIcon, SearchIcon, Settings2Icon } from 'lucide-react';
import {
    createContext,
    Fragment,
    lazy,
    use,
    useCallback,
    useDeferredValue,
    useEffect,
    useId,
    useLayoutEffect,
    useMemo,
    useRef,
    useState,
    type CSSProperties,
    type KeyboardEvent,
    type MouseEvent as ReactMouseEvent,
    type ReactNode,
    type RefObject,
} from 'react';
import { Suspense } from '@/components/suspense';
import { announce } from '@ui-sdk/core';
import { actionsOf } from '@/components/actions/action-group-menu';
import { useActionRunner, type ActionRunner } from '@/components/actions/action-runner';
import { isShown, recordActionRun, RowActions, rowSlots } from '@/components/actions/record-actions';
import { isPanelUrl } from '@/components/actions/action-trigger';
import { ResourceHeaderActions } from '@/components/actions/header-actions';
import { DataTablePagination, paginationSummary } from '@/components/data-table-pagination';
import { DataTableScroll } from '@/components/data-table-scroll';
import { AliasedIcon } from '@/components/icon';
import { useIsBelow } from '@/components/patterns/use-breakpoint';
import { RenderHook } from '@/components/render-hook';
import { FiltersTrigger } from '@/components/filters/filters-button';
import type { CellEdit } from '@/components/columns/cell-write';
import { ColumnCell, isEditableColumn } from '@/components/columns/column-cell';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Skeleton } from '@/components/ui/skeleton';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { useBulkSelection } from '@/hooks/use-bulk-selection';
import { useFilterLabels } from '@/hooks/use-filter-labels';
import { useRowNavigation } from '@/hooks/use-row-navigation';
import { useTranslator } from '@/lib/i18n';
import { listFeatures, type ClientTable, type ListFeatures } from '@/lib/table-features';

// The toolbar's actions and the selection bar load apart from the list's own code, as the list shows.
const DataTableBulkBar = lazy(() =>
    import('@/components/data-table-bulk-bar').then((module) => ({
        default: module.DataTableBulkBar,
    })),
);
// A list's cards, on a phone or for a columns layout, and a row's expansion, with the entries it shows, load as they
// first show.
const DataTableCards = lazy(() =>
    import('@/components/data-table-cards').then((module) => ({
        default: module.DataTableCards,
    })),
);
const RowExpansion = lazy(() =>
    import('@/components/data-table-row').then((module) => ({
        default: module.RowExpansion,
    })),
);
const HeaderTooltip = lazy(() =>
    import('@/components/data-table-header-tooltip').then((module) => ({
        default: module.DataTableHeaderTooltip,
    })),
);
const ExpandToggle = lazy(() =>
    import('@/components/data-table-row').then((module) => ({
        default: module.ExpandToggle,
    })),
);
// A list's filters beside it, above, below or in a sidebar, load with the first list that has them.
const FiltersPanel = lazy(() =>
    import('@/components/filters/table-filters').then((module) => ({
        default: module.FiltersPanel,
    })),
);
// A list's tabs load with the first list that has them.
const DataTableTabs = lazy(() =>
    import('@/components/data-table-tabs').then((module) => ({
        default: module.DataTableTabs,
    })),
);
// A grouped list's group rows load with the first list that has groups.
const DataTableGroupRow = lazy(() =>
    import('@/components/data-table-group-row').then((module) => ({
        default: module.DataTableGroupRow,
    })),
);
const DataTableGroupHeading = lazy(() =>
    import('@/components/data-table-group-row').then((module) => ({
        default: module.DataTableGroupHeading,
    })),
);
// What the toolbar's View button opens, the sort, the group, the column manager and the saved views, with the
// filters on a narrow list, loads as it first opens.
const DataTableView = lazy(() =>
    import('@/components/data-table-view').then((module) => ({
        default: module.DataTableView,
    })),
);
// The saved views' code, which lays the columns out as the user's default view does, loads with a list that keeps them.
const SavedViewLayout = lazy(() =>
    import('@/components/saved-views-menu').then((module) => ({
        default: module.SavedViewLayout,
    })),
);
// The modal of a table whose rows preview their record, which loads as a row first opens it.
const ViewModal = lazy(() =>
    import('@/components/actions/view-modal').then((module) => ({
        default: module.ViewModal,
    })),
);

// The empty state and the filters' chips show only on some visits, so the list's first load leaves their code out.
const DataTableEmpty = lazy(() =>
    import('@/components/data-table-empty').then((module) => ({
        default: module.DataTableEmpty,
    })),
);
const FilterIndicators = lazy(() =>
    import('@/components/filters/filter-indicators').then((module) => ({
        default: module.FilterIndicators,
    })),
);
const DataTableLive = lazy(() =>
    import('@/components/data-table-live').then((module) => ({ default: module.DataTableLive })),
);
const DataTablePolling = lazy(() =>
    import('@/components/data-table-polling').then((module) => ({
        default: module.DataTablePolling,
    })),
);

const helper = createColumnHelper<ListFeatures, ResourceRecord>();

const NO_CLIENT = { options: {}, state: {} };

/**
 * A table that another page embeds, such as a relation manager's under a record's edit page. Its state lives in the
 * page's query string under `namespace`, as `posts[page]`, its visits reload the page's prop `prop` alone, and its
 * rows link nowhere: their actions run under `recordUrl`, through `runnerFor`'s runner, which also renders their
 * modal. Its selection's actions run under `url`, through `runner`. A table `withoutPagination` shows its first
 * records alone, with no pager.
 */
export type EmbeddedTable = {
    namespace: string;
    prop: string;
    withoutPagination?: boolean;
    recordUrl: (record: ResourceRecord) => string;
    runnerFor: (record: ResourceRecord) => ActionRunner;
    url: string;
    runner: ActionRunner;
};

type Props = {
    resource: Resource;
    records: Records;
    can: RecordAbilities;
    recordUrls?: RecordUrls;
    recordActions?: RecordActionStates;
    bulkActions?: BulkActionNames;
    /** The version of each record that a bulk action requiring versions may select. */
    recordVersions?: RecordVersions;
    /**
     * What each of the toolbar's actions that run on no record is for the user, by name, and the list page's header
     * actions, of which the empty state offers those that the table names.
     */
    toolbarStates?: Record<string, RecordActionState>;
    headerActions?: ActionItem[];
    query: TableQuery;
    /** The groups of the page's records, in order, when the query groups them. */
    groups?: RecordGroup[] | null;
    /** The chips of the custom filters that the query sets, by filter name, as their `indicators` give them. */
    filterIndicators?: Record<string, FilterIndicator[]> | null;
    /** How many records each tab with a badge keeps, by name, once the deferred prop arrives. */
    tabCounts?: Record<string, number> | null;
    /** Whether the search engine found more records than the list reads of it, so that the search should be refined. */
    searchCapped?: boolean;
    canCreate?: boolean;
    /** Other props of the page that read the list's query, such as its widgets', which each change of it reloads. */
    queryProps?: string[];
    embedded?: EmbeddedTable;
    /**
     * A simple resource's list, which edits its records in its modal: the URL of the list that opens the modal on a
     * record, which a row that the user may update leads to through a partial reload of `only`, rather than to the
     * record's edit page.
     */
    editInModal?: { url: (record: ResourceRecord) => string; only: string[] };
    /**
     * A row's expansion that the page draws from the row's own data, as the Activity page draws an entry's changes,
     * rather than the entries of the table's infolist, which load as the row opens.
     */
    renderExpansion?: (record: ResourceRecord) => ReactNode;
};
type Params = Record<string, FilterValue | number | undefined>;

/** The props that change with the list's query: its records, and what they allow. */
export const RECORD_PROPS = [
    'records',
    'groups',
    'can',
    'recordUrls',
    'recordActions',
    'bulkActions',
    'recordVersions',
    'filterIndicators',
    'searchCapped',
];

/** How often a live list polls in a panel that no Reverb server reaches, in milliseconds. */
const LIVE_POLLING = 15_000;

/** The filter key under which the query carries the open tab, which the query string names `tab`. */
const TAB = 'tab';

/** The query string's group, which an empty value sends to turn a default group off. */
const GROUP = 'group';

/** The name under which the inputs' searches hold the list's own, beside each column's that searches on its own. */
const LIST_SEARCH = '';

/** Whether two sets of searches search the same, a blank search counting as none. */
function sameSearches(a: Record<string, string>, b: Record<string, string>) {
    return [...new Set([...Object.keys(a), ...Object.keys(b)])].every((name) => (a[name] ?? '') === (b[name] ?? ''));
}

/** The rows a list that is loading its first records shows. */
const SKELETON_ROWS = 5;

/** The selection and actions columns, which stay first and last whatever the viewer's layout. */
const SELECT = 'select';
const EXPAND = 'expand';
const ACTIONS = 'actions';
/** The selection column's width in pixels, where a pinned column after it starts. */
const SELECT_WIDTH = 40;

/** The container size of a table from which its rows' actions show their labels beside their icons. */
const ROW_ACTIONS_LABELED_FROM: ContainerSize = '4xl';

/** The rows that a list's first render shows, which the rest follow in a render of their own (React's deferred value). */
const EAGER_ROWS = 20;
/**
 * How long, in milliseconds, the records of the table's last visit stay before their summary is announced, so that
 * quick changes, such as paging through, are read once.
 */
const ANNOUNCE_DELAY = 500;

const NO_RECORD_URLS: RecordUrls = {};
const NO_RECORD_ACTIONS: RecordActionStates = {};
const NO_STATES: RecordActionStates[string] = {};
const NO_BULK_ACTIONS: BulkActionNames = {};
const NO_RECORD_VERSIONS: RecordVersions = {};
const NO_QUERY_PROPS: string[] = [];
const NO_ACTIONS: ActionItem[] = [];

/**
 * The selection column's cells, `SELECT_WIDTH` wide at least, which a squeezed table keeps. A checkbox is smaller than
 * WCAG's 24px target, so the cell keeps that much space clear around it, up to the next cell, whose sort button reaches
 * into the cell's own padding and where a click on a row follows its link.
 */
const SELECT_CELL = 'w-10 min-w-10';

const ALIGNMENTS: Record<Alignment, string> = {
    start: 'text-start',
    center: 'text-center',
    end: 'text-end',
};

const TITLE_ALIGNMENTS: Record<Alignment, string | undefined> = {
    start: undefined,
    center: 'mx-auto',
    end: 'ms-auto',
};

const VERTICAL_ALIGNMENTS: Record<VerticalAlignment, string> = {
    start: 'align-top',
    center: 'align-middle',
    end: 'align-bottom',
};

/** The cells of a table with borders between its columns. */
const COLUMN_BORDERS = '[&_td:not(:last-child)]:border-e [&_th:not(:last-child)]:border-e';

/** A column shown from a container size up is hidden in a narrower table. */
const VISIBLE_FROM: Record<ContainerSize, string> = {
    xs: 'hidden @xs:table-cell',
    sm: 'hidden @sm:table-cell',
    md: 'hidden @md:table-cell',
    lg: 'hidden @lg:table-cell',
    xl: 'hidden @xl:table-cell',
    '2xl': 'hidden @2xl:table-cell',
    '3xl': 'hidden @3xl:table-cell',
    '4xl': 'hidden @4xl:table-cell',
    '5xl': 'hidden @5xl:table-cell',
    '6xl': 'hidden @6xl:table-cell',
    '7xl': 'hidden @7xl:table-cell',
};

/**
 * A list's table. A client-side table, `clientSide` in its schema, sorts and searches its records in the browser once
 * the features that do it have loaded, in a chunk of their own, and the server does until then. The table is drawn
 * from the first paint either way, and built again with those features once they arrive, since TanStack takes a
 * table's features as it creates it.
 */
export function DataTable(props: Props) {
    const client = useClientTable(!!props.resource.table.clientSide && !props.embedded);
    return <ListTable key={client ? 'client' : 'server'} {...props} client={client} />;
}

/** What sorts and searches a client-side table's records in the browser, once its chunk has loaded. */
function useClientTable(enabled: boolean): ClientTable | undefined {
    const [client, setClient] = useState<ClientTable>();
    useEffect(() => {
        if (!enabled) return;
        let live = true;
        void import('@/lib/client-table-features').then((module) => live && setClient(module.clientTable));
        return () => {
            live = false;
        };
    }, [enabled]);
    return enabled ? client : undefined;
}

function ListTable({
    resource,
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
    tabCounts,
    searchCapped = false,
    canCreate = false,
    queryProps = NO_QUERY_PROPS,
    embedded,
    editInModal,
    renderExpansion,
    client,
}: Props & { client?: ClientTable }) {
    const { panel, auth, savedViews } = usePage<{
        savedViews?: SavedViews | null;
    }>().props;
    const t = useTranslator();
    const formattingLocale = panel.formattingLocale;
    const base = `${panel.path}/${resource.slug}`;
    const key = (record: ResourceRecord) => recordKey(resource, record);
    const allows = (record: ResourceRecord, ability: RecordAbility) => can[key(record)]?.includes(ability) ?? false;
    // A row leads where the table's `record_url` says, or else to the record's edit page, or its View page when
    // the user may only view it. An embedded table's rows open their actions instead, and so do the rows of a table
    // whose rows do something else on a click.
    const recordClick = resource.table.recordClick ?? 'page';
    const rowTarget = (record: ResourceRecord): RowTarget | null => {
        if (embedded || recordClick !== 'page') return null;
        const rowKey = key(record);
        if (Object.hasOwn(recordUrls, rowKey)) {
            const url = recordUrls[rowKey];
            return url === null || !isSafeUrl(url) ? null : { url, cacheTags: linkCacheTags(panel.path, url) };
        }
        const cacheTags = [resourceCacheTag(resource.slug), recordCacheTag(resource.slug, rowKey)];
        if (editInModal && allows(record, 'update'))
            return { url: editInModal.url(record), cacheTags: [], only: editInModal.only };
        if (allows(record, 'update')) return { url: `${recordUrl(base, resource, record)}/edit`, cacheTags };
        if (allows(record, 'view')) return { url: recordUrl(base, resource, record), cacheTags };
        return null;
    };
    // A record can be selected when it allows one of the table's bulk actions, or any record of a selectable table
    // whose page offers an action that reads the selection.
    const readers = actionsOf(resource.table.recordActions).filter((action) => action.selectedRecordsField);
    const readsSelection =
        resource.table.selectable === true &&
        records.data.some((record) => readers.some((action) => recordActions[key(record)]?.[action.name]));
    const isSelectable = (record: ResourceRecord) => readsSelection || Object.hasOwn(bulkActions, key(record));
    const selectable = records.data.some(isSelectable);
    // The searches as the inputs hold them: the list's, under no name, and each column's that searches on its own.
    const querySearches = useMemo(
        (): Record<string, string> => ({
            ...query.searchColumns,
            [LIST_SEARCH]: query.search ?? '',
        }),
        [query.search, query.searchColumns],
    );
    const [searches, setSearches] = useState<Record<string, string>>(querySearches);
    // The searches the list was last visited with, which the inputs follow when a visit changes them.
    const searched = useRef(querySearches);
    const [loading, setLoading] = useState(false);
    const { [TAB]: tabValue, ...filters } = query.filters;
    const tabs = resource.table.tabs ?? [];
    const tab = typeof tabValue === 'string' ? tabValue : (resource.table.defaultTab ?? tabs[0]?.name);
    const tableGroups = resource.table.groups ?? [];
    const optionsUrl = base;
    const labels = useFilterLabels(resource.table.filters, filters, optionsUrl);
    const schemaColumns = useMemo(
        () => new Map(resource.table.columns.map((column) => [column.name, column])),
        [resource.table.columns],
    );
    const selection = useBulkSelection(query, records.data.filter(isSelectable).map(key));
    // A client-side table sorts and searches in the browser, and a list that scrolls infinitely joins its pages.
    const clientSide = !!client;
    const infinite = !!resource.table.infiniteScroll && !embedded;
    const tableId = useId();
    const tableElement = useRef<HTMLTableElement>(null);
    const frame = useRef<HTMLDivElement>(null);
    // The box that the table scrolls sideways in, in state so that a table mounted anew is measured anew.
    const [scrollBox, setScrollBox] = useState<HTMLDivElement | null>(null);
    const tableRef = useCallback((table: HTMLTableElement | null) => {
        tableElement.current = table;
        // The registry's table scrolls in the container it wraps itself in.
        setScrollBox(table?.parentElement instanceof HTMLDivElement ? table.parentElement : null);
    }, []);
    const head = useRef<HTMLTableSectionElement>(null);
    const listRunner = useActionRunner(
        resource.slug,
        base,
        embedded ? undefined : resource.table.recordActions,
        embedded ? undefined : 'resource',
    );
    const runnerFor = (record: ResourceRecord) => embedded?.runnerFor(record) ?? listRunner;

    // The viewer's layout of the table, which the browser keeps per user, panel and resource (D22), over the table's
    // own, with its density.
    const layoutKey = userStorageKey('layout', { auth, panel }, `${base}${embedded ? `:${embedded.namespace}` : ''}`);
    const density = resource.table.density ?? undefined;
    const tableLayout = useMemo(
        () => defaultLayout(resource.table.columns, density),
        [resource.table.columns, density],
    );
    const [layout, setLayout] = useState(() => readLayout(layoutKey, resource.table.columns, density));
    useEffect(() => writeLayout(layoutKey, layout), [layoutKey, layout]);
    // The columns the viewer shows, in their order, of which the one that names each row holds its link.
    const shownColumns = orderedColumns(
        layout,
        resource.table.columns.map((column) => column.name),
    ).flatMap((name) => (layout.columnVisibility[name] === false ? [] : (schemaColumns.get(name) ?? [])));
    const linkColumn = rowLinkColumn(shownColumns, resource.recordTitleAttribute);
    // The selection, the row's title and its actions stay in view as the other columns scroll sideways, as do the
    // columns that the viewer pins, after the selection. On a phone, the title would take the width that the rest
    // scrolls through, so it scrolls with them.
    const narrow = useIsBelow('sm');
    const actionsPosition = resource.table.recordActionsPosition ?? 'afterColumns';
    const title = !narrow && linkColumn && !layout.pinned.includes(linkColumn) ? linkColumn : undefined;
    // A row of every column would scroll sideways on a phone, so there each record is a card, unless the table opts
    // out, and a table with a columns layout lays its records out as cards at every width.
    const columnsLayout = resource.table.columnsLayout ?? [];
    const cards = columnsLayout.length > 0 || (narrow && resource.table.withoutStackedOnMobile !== true);
    // The table's expansion, which loads as a prop of the list's page, so that an embedded table has none.
    const expansion = embedded ? undefined : (resource.table.expansion ?? undefined);
    const expands = !!expansion || !!renderExpansion;
    const [expanded, setExpanded] = useState<Record<string, boolean>>({});
    const toggleExpanded = (rowKey: string) =>
        setExpanded((current) =>
            current[rowKey]
                ? Object.fromEntries(Object.entries(current).filter(([shown]) => shown !== rowKey))
                : resource.table.expandSingle
                  ? { [rowKey]: true }
                  : { ...current, [rowKey]: true },
        );
    // The View page of the record that a row previews, in a modal, which stays mounted as it closes.
    const [preview, setPreview] = useState<{ url: string; open: boolean } | null>(null);
    const columnPinning = useMemo(() => {
        const toggle = expands ? [EXPAND] : [];
        const lead = {
            afterColumns: [SELECT, ...toggle],
            beforeColumns: [SELECT, ...toggle, ACTIONS],
            beforeCells: [ACTIONS, SELECT, ...toggle],
        };
        return {
            start: [...lead[actionsPosition], ...layout.pinned, ...(title ? [title] : [])],
            end: actionsPosition === 'afterColumns' ? [ACTIONS] : [],
        };
    }, [actionsPosition, layout.pinned, title, expands]);
    // The table mounts anew as the list leaves its cards or a lazy part above it loads, and its scroller with it, which
    // these then measure again.
    useStickyHeader(scrollBox, head);
    useScrollEdges(frame, scrollBox);
    usePinnedOffsets(scrollBox, JSON.stringify(columnPinning));

    /** The width that the column with `id` renders at, which a pinned column keeps. */
    const widthOf = (id: string) =>
        tableElement.current?.querySelector<HTMLElement>(`th[data-column="${CSS.escape(id)}"]`)?.offsetWidth;

    // The schema and `canCreate` don't change with the query; the abilities, URLs and actions belong to the records.
    // An embedded table is one prop of its page, which holds all of them.
    const visitOptions = {
        preserveState: true,
        preserveScroll: true,
        replace: true,
        only: embedded ? [embedded.prop] : [...RECORD_PROPS, 'query', ...queryProps],
        // A visit of its own starts the pages of a list that scrolls infinitely again, rather than joining them.
        reset: infinite ? RECORD_PROPS : undefined,
        onStart: () => setLoading(true),
        onFinish: () => setLoading(false),
    };

    /** The query string of `next`'s searches, each column's that is blank sending none. */
    const searchParams = (next: Record<string, string>): Params =>
        Object.fromEntries(
            Object.entries(next).map(([name, value]) => [
                name === LIST_SEARCH ? 'search' : `search_columns[${name}]`,
                value || undefined,
            ]),
        );

    /**
     * The list's query string with `changes`, filtered by `next`. A list whose filters the user cleared sends an empty
     * `filter[]`, as the filters' defaults would filter it otherwise; `defaults` sends none, to filter it by them again.
     */
    const listParams = (changes: Params, next = filters, defaults = false): Params => {
        const cleared = !defaults && !Object.keys(next).length && resource.table.filters.some(hasDefault);
        const params: Params = {
            ...searchParams(querySearches),
            sort: sortParam(query.sort),
            [GROUP]: groupParam(resource.table, query.group),
            page: query.page ?? undefined,
            per_page: query.perPage ?? undefined,
            tab: tabs.length ? tab : undefined,
            ...Object.fromEntries(Object.entries(next).map(([name, value]) => [`filter[${name}]`, value])),
            ...changes,
        };
        const data = Object.fromEntries(
            Object.entries(params).filter(([name, value]) => value !== undefined && (value !== '' || name === GROUP)),
        );
        return cleared ? { ...data, 'filter[]': '' } : data;
    };

    // A visit of the table's own, after a search, a filter, a tab, a page or a sort, announces the summary of the
    // records it brings, which a screen reader otherwise doesn't hear of (WCAG 2.2 SC 4.1.3).
    const announcing = useRef(false);
    useEffect(() => {
        if (!announcing.current) return;
        const timer = setTimeout(() => {
            announcing.current = false;
            announce(paginationSummary(records, t, cappedTotal(records, resource.table.countLimit, searchCapped)));
        }, ANNOUNCE_DELAY);
        return () => clearTimeout(timer);
    }, [records]);

    /** Visits the list with `changes` to its query string, filtered by `next`, as `listParams` builds it. */
    const visit = (changes: Params, next = filters, defaults = false) => {
        announcing.current = true;
        const state = listParams(changes, next, defaults);
        if (embedded)
            router.get(withoutNamespace(embedded.namespace), namespaced(embedded.namespace, state), visitOptions);
        else router.get(base, state, visitOptions);
    };

    /**
     * Shows a sort or a search of a client-side table, which the browser applies itself, in the list's address and its
     * `query` prop, without a request.
     */
    const showQuery = (changes: Params, next: Partial<TableQuery>) => client?.show(base, listParams(changes), next);

    const sortBy = (sort: string | undefined) =>
        clientSide ? showQuery({ sort }, { sort: sortLevels(sort) }) : visit({ sort, page: undefined });

    const applyFilters = (next: Record<string, FilterValue>) => visit({ page: undefined }, next);
    const changeFilter = (name: string, value: FilterValue | undefined) => {
        const next = { ...filters };
        if (value === undefined) delete next[name];
        else next[name] = value;
        applyFilters(next);
    };

    const reset = () => {
        const cleared = Object.fromEntries(Object.keys(searches).map((name) => [name, '']));
        searched.current = cleared;
        setSearches(cleared);
        visit({ ...searchParams(cleared), page: undefined }, {}, true);
    };

    /** Searches what the inputs hold, unless the list was last visited with it. */
    const commitSearch = (next = searches) => {
        if (sameSearches(next, searched.current)) return;
        searched.current = next;
        if (!clientSide) return visit({ ...searchParams(next), page: undefined });
        const { [LIST_SEARCH]: search, ...columns } = next;
        showQuery(searchParams(next), {
            search: search || null,
            searchColumns: Object.fromEntries(Object.entries(columns).filter(([, value]) => value)),
        });
    };

    useEffect(() => {
        if (sameSearches(querySearches, searched.current)) return;
        searched.current = querySearches;
        setSearches(querySearches);
    }, [querySearches]);

    // The inputs search as the user types, once they have been still for the table's debounce, unless the table
    // searches as an input loses the focus.
    const debounce = searchDebounce(resource.table);
    useEffect(() => {
        if (resource.table.searchOnBlur || sameSearches(searches, searched.current)) return;
        const timer = setTimeout(() => commitSearch(searches), debounce);
        return () => clearTimeout(timer);
    }, [searches]);
    const searchInput = (name: string) => ({
        value: searches[name] ?? '',
        onValueChange: (value: string) => setSearches((current) => ({ ...current, [name]: value })),
        onBlur: resource.table.searchOnBlur ? () => commitSearch() : undefined,
        onKeyDown: resource.table.searchOnBlur
            ? (event: KeyboardEvent<HTMLInputElement>) => event.key === 'Enter' && commitSearch()
            : undefined,
    });

    // A list that polls reloads its records alone, so its query, and with it the selection, stays. It pauses while a
    // save is in flight, which would otherwise race it for the save's toast (see `isWriting`).
    // A list that scrolls infinitely polls while it shows its first page alone, which a reload replaces.
    // A list of a panel that broadcasts refreshes as its records change, or polls when no Reverb server reaches it.
    const live = !embedded ? resource.table.live : undefined;
    const polling = resource.table.pollingInterval ?? (live && !panel.broadcasting ? LIVE_POLLING : undefined);
    const scrolledOn = infinite && records.data.length > records.per_page;

    // The browser remembers the user's last query of the list, which a visit from another page to the list without
    // one, such as from the sidebar or after a save or a delete, returns to (D22). A list that the browser loads by its
    // address shows what the address says. An embedded table's state is its page's, which the page's address holds,
    // and a table without query persistence forgets its query, as one that searches readers' emails must.
    const listKey = userStorageKey('list', { auth, panel }, base);
    const restored = useRef(false);
    useEffect(() => {
        if (embedded) return;
        if (resource.table.withoutQueryPersistence) return removeStorage(listKey);
        const current = window.location.search.slice(1);
        if (!restored.current) {
            restored.current = true;
            const loaded = isDocumentLoad();
            const stored = readStorage(listKey);
            if (current === '' && stored && !loaded) {
                router.visit(`${base}?${stored}`, visitOptions);
                return;
            }
        }
        writeStorage(listKey, withoutCarriedTotal(current));
    }, [query]);

    // The column definitions change with the schema alone: what a cell needs from the records of a visit, their
    // links and actions, it reads from `RowsContext`, so a visit renders the new rows without rebuilding the columns.
    const columns = useMemo(
        () =>
            helper.columns([
                ...(selectable
                    ? [
                          helper.display({
                              id: SELECT,
                              size: SELECT_WIDTH,
                              enableHiding: false,
                              header: ({ table }) => <SelectPageCheckbox table={table} />,
                              cell: ({ row }) => row.getCanSelect() && <SelectRowCheckbox row={row} />,
                          }),
                      ]
                    : []),
                ...(expands
                    ? [
                          helper.display({
                              id: EXPAND,
                              size: SELECT_WIDTH,
                              enableHiding: false,
                              header: () => <span className="sr-only">{t('table.expand.label')}</span>,
                              cell: ({ row }) => <ExpandCell record={row.original} />,
                          }),
                      ]
                    : []),
                ...resource.table.columns.map((column) =>
                    helper.accessor((row) => row[column.name], {
                        id: column.name,
                        header: column.label,
                        enableSorting: column.sortable,
                        enableHiding: column.toggleable,
                        minSize: MIN_COLUMN_WIDTH,
                        maxSize: MAX_COLUMN_WIDTH,
                        cell: (info) => <DataCell column={column} value={info.getValue()} record={info.row.original} />,
                    }),
                ),
                helper.display({
                    id: ACTIONS,
                    header: () => <span className="sr-only">{t('table.actions.label')}</span>,
                    enableHiding: false,
                    cell: ({ row }) => <ActionsCell record={row.original} />,
                }),
            ]),
        [resource.table.columns, selectable, expands, t],
    );

    const sorting: SortingState = query.sort.map((level) => ({
        id: level.name,
        desc: level.descending,
    }));
    // A client-side table's options and state of the features that only it loads, which every list's types leave out.
    const { options: clientOptions, state: clientState } = client?.table(resource.table.columns, query) ?? NO_CLIENT;

    const table = useTable({
        ...clientOptions,
        features: client?.features ?? listFeatures,
        columns,
        data: records.data,
        getRowId: key,
        enableRowSelection: (row) => isSelectable(row.original),
        manualSorting: !clientSide,
        // A shift-click on a header adds its column to the sort, as the next level.
        enableMultiSort: true,
        maxMultiSortColCount: MAX_SORT_LEVELS,
        // With a default sort, a list the user stops sorting is sorted by default again, so the toggle only
        // flips the direction.
        enableSortingRemoval: !resource.table.defaultSort,
        state: {
            sorting,
            columnVisibility: layout.columnVisibility,
            columnOrder: layout.columnOrder,
            columnPinning,
            columnSizing: layout.columnSizing,
            rowSelection: selection.rowSelection,
            ...clientState,
        },
        onSortingChange: (updater) => {
            const next = functionalUpdate(updater, sorting);
            sortBy(sortParam(next.map((level) => ({ name: level.id, descending: level.desc }))));
        },
        onColumnVisibilityChange: (updater) =>
            setLayout((current) => ({
                ...current,
                columnVisibility: functionalUpdate(updater, current.columnVisibility),
            })),
        onColumnSizingChange: (updater) =>
            setLayout((current) => ({
                ...current,
                columnSizing: functionalUpdate(updater, current.columnSizing),
            })),
        onRowSelectionChange: selection.onRowSelectionChange,
    });

    // A long page shows its first rows at once, and the rest in a render of their own that doesn't hold the first paint.
    const settled = useDeferredValue(true, false);
    const rows = table.getRowModel().rows;
    // A client-side table's pages count the records that its search in the browser leaves, which its rows are.
    const paged = useMemo(
        () =>
            clientSide
                ? shownRecords(
                      records,
                      rows.map((row) => row.original),
                  )
                : records,
        [clientSide, records, rows],
    );
    const eagerRows = settled ? rows : rows.slice(0, EAGER_ROWS);
    // A grouped page's rows run under their groups' rows, and a collapsed group's rows hide.
    const [collapsed, setCollapsed] = useState<Record<string, boolean>>({});
    const runs = groupRows(eagerRows, query.group ? (infinite ? joinGroups(groups) : groups) : null);
    const isCollapsed = (group: RecordGroup | null) => !!group && !!collapsed[groupId(group)];
    const shownRows = runs.flatMap((run) => (isCollapsed(run.group) ? [] : run.rows));
    const rowIndexes = new Map(shownRows.map((row, index) => [row.id, index]));
    const navigation = useRowNavigation({
        count: shownRows.length,
        onToggle: (index) => {
            const row = shownRows[index];
            if (row?.getCanSelect()) row.toggleSelected();
        },
    });
    const groupSpec = tableGroups.find((group) => group.name === query.group?.name);
    /** The props of a group's row or heading: its title, and whether it collapses its records. */
    const groupProps = (group: RecordGroup) => ({
        title: groupTitle(group, groupSpec, t, formattingLocale),
        collapsible: !!groupSpec?.collapsible,
        collapsed: isCollapsed(group),
        onToggle: () =>
            setCollapsed((current) => ({
                ...current,
                [groupId(group)]: !current[groupId(group)],
            })),
    });

    /** The width that a column keeps whatever its content: the one the viewer gave it, or kept as they pinned it. */
    const fixedWidth = (column: TableColumn) =>
        layout.columnSizing[column.id] !== undefined ? column.getSize() : undefined;
    const cellStyle = (column: TableColumn): CSSProperties | undefined => {
        const width = fixedWidth(column);
        const own = schemaColumns.get(column.id)?.width;
        return {
            ...(width === undefined ? (own ? { width: own } : {}) : { width, minWidth: width }),
            ...pinnedInset(column),
        };
    };
    const startEdge = table.getStartVisibleLeafColumns().at(-1)?.id;
    const endEdge = table.getEndVisibleLeafColumns()[0]?.id;
    /** The attributes of a pinned column's cells, which mark it and its side, and the edge of the pinned ones. */
    const pinnedProps = (column: TableColumn) => {
        const side = column.getIsPinned();
        if (!side) return {};
        const edge = column.id === startEdge ? 'start' : column.id === endEdge ? 'end' : undefined;
        return {
            'data-pinned': side,
            'data-pin-index': column.getPinnedIndex(),
            'data-pin-edge': edge,
        };
    };
    /**
     * A pinned column's cells stay in view as the rest scroll under them, on a surface of their own, and the last of
     * those at the start, or the first of those at the end, casts a shadow over them while there are some.
     */
    const pinnedClassName = (column: TableColumn, layer: string, surface: string) => {
        const side = column.getIsPinned();
        if (!side) return undefined;
        const edge = column.id === startEdge ? 'start' : column.id === endEdge ? 'end' : undefined;
        return cn('sticky', layer, surface, edge && PIN_EDGE[edge]);
    };
    const cellClassName = (column: TableColumn) =>
        column.id === ACTIONS
            ? 'w-px text-end whitespace-nowrap'
            : column.id === SELECT
              ? SELECT_CELL
              : column.id === EXPAND
                ? 'w-10 pe-0'
                : cn(columnClassName(schemaColumns.get(column.id)), verticalAlignment(schemaColumns.get(column.id)));

    // The rows' actions take the same slots on every row, which a slot keeps that any row of the page fills. Edit and
    // View only show inline where no row opens its record, as in a table `without_record_url`.
    const rowsOpenRecords = records.data.some((record) => rowTarget(record) !== null);
    // A row's actions with an icon show it alone, with their label as its name and tooltip, until the table is as wide
    // as `ROW_ACTIONS_LABELED_FROM`, unless they set where their labels show themselves.
    const rowItems = useMemo(
        () =>
            resource.table.recordActions.map((item) =>
                'group' in item ? item : { ...item, labeledFrom: item.labeledFrom ?? ROW_ACTIONS_LABELED_FROM },
            ),
        [resource.table.recordActions],
    );
    const slots = useMemo(() => rowSlots(rowItems, rowsOpenRecords), [rowItems, rowsOpenRecords]);
    const fills = (item: ActionItem | undefined) =>
        !!item && records.data.some((record) => isShown(item, recordActions[key(record)] ?? NO_STATES));
    const reserved = { primary: fills(slots.primary), menu: fills(slots.menu) };
    const selected = Object.keys(selection.rowSelection).filter((id) => selection.rowSelection[id]);
    /** How the record's actions run, from its row. */
    const recordRun = (record: ResourceRecord) =>
        recordActionRun(
            {
                items: resource.table.recordActions,
                states: recordActions[key(record)] ?? NO_STATES,
                resource,
                record,
                recordUrl: embedded?.recordUrl(record) ?? recordUrl(base, resource, record),
                runner: runnerFor(record),
                selected,
                tableProp: embedded?.prop,
            },
            t,
        );
    const tableActions = actionsOf(resource.table.recordActions);
    // The rows' versions as the latest visit sent them, which a write that waited for another sends.
    const versions = useRef(recordVersions);
    versions.current = recordVersions;
    const rowsContext: RowsContextValue = {
        target: rowTarget,
        selectRow: (id, selected, range) =>
            selection.toggle(
                id,
                selected,
                range,
                shownRows.filter((row) => row.getCanSelect()).map((row) => row.id),
            ),
        linkColumn,
        title,
        panelPath: panel.path,
        focusableLinks: cards,
        newTab: resource.table.openRecordUrlInNewTab === true,
        columnAction: (record, name) => {
            const action = tableActions.find((candidate) => candidate.name === name);
            const { states, run } = recordRun(record);
            if (!action || !states[name] || states[name].disabled) return null;
            return { label: action.label, run: (trigger) => run(action, trigger) };
        },
        edit: (record, column) => {
            if (embedded || resource.table.readOnly === true || !allows(record, 'update')) return null;
            const rowKey = key(record);
            return {
                url: `${recordUrl(base, resource, record)}/columns/${encodeURIComponent(column.name)}`,
                slug: resource.slug,
                keyName: resource.recordRouteKeyName,
                key: rowKey,
                version: () => versions.current[rowKey],
            };
        },
        expandToggle: (record) => {
            const rowKey = key(record);
            return (
                <Suspense>
                    <ExpandToggle
                        expanded={!!expanded[rowKey]}
                        controls={expansionId(rowKey)}
                        title={recordTitle(resource, record)}
                        onToggle={() => toggleExpanded(rowKey)}
                    />
                </Suspense>
            );
        },
        actions: (record) => (
            <RowActions
                items={rowItems}
                states={recordActions[key(record)] ?? NO_STATES}
                resource={resource}
                record={record}
                recordUrl={embedded?.recordUrl(record) ?? recordUrl(base, resource, record)}
                runner={runnerFor(record)}
                view="link"
                slots={slots}
                reserved={reserved}
                selected={selected}
                tableProp={embedded?.prop}
            />
        ),
    };

    const expansionId = (rowKey: string) => `${tableId}-expansion-${encodeURIComponent(rowKey)}`;
    /** The expansion of the row of `record`: the page's own, or the entries of the table's infolist. */
    const expansionOf = (record: ResourceRecord, rowKey: string) =>
        renderExpansion ? (
            <div id={expansionId(rowKey)}>{renderExpansion(record)}</div>
        ) : (
            expansion && (
                <Suspense>
                    <RowExpansion
                        id={expansionId(rowKey)}
                        infolist={expansion}
                        url={base}
                        recordKey={rowKey}
                        title={recordTitle(resource, record)}
                    />
                </Suspense>
            )
        );
    /** Whether a click on the row of `record` does something besides following its link: what `clickRow` does. */
    const clicks = (record: ResourceRecord, canSelect: boolean) =>
        (recordClick === 'select' && canSelect) ||
        (recordClick === 'expand' && expands) ||
        (recordClick === 'preview' && !embedded && allows(record, 'view'));
    /**
     * What a press, a release or a click on a row does, as the table's `record_click` says: it follows the row's link
     * by default, or selects the row, expands it, or previews its record in a modal.
     */
    const clickRow = (event: ReactMouseEvent<HTMLElement>, record: ResourceRecord, toggleSelected: () => void) => {
        if (recordClick === 'page') return forwardToRowLink(event);
        if (event.type !== 'click' || !isRowClick(event) || !clicks(record, true)) return;
        if (recordClick === 'select') toggleSelected();
        else if (recordClick === 'expand') toggleExpanded(key(record));
        else setPreview({ url: recordUrl(base, resource, record), open: true });
    };
    /** The tint of a row: its record's color, or else every other row's in a striped table. */
    const rowTint = (record: ResourceRecord, index: number) => {
        const color = recordColor(record);
        if (color) return colorClass(color, 'tint');
        return resource.table.striped && index % 2 === 1 ? 'bg-inset' : undefined;
    };

    const narrowed = !!query.search || Object.keys(query.searchColumns).length > 0 || Object.keys(filters).length > 0;
    // The columns that the viewer shows and that search on their own, each with its input under the list's search.
    const columnSearches = shownColumns.filter((column) => column.searchableIndividually);
    // The filters open behind a button, unless the table lays them out beside the list, which they then are once the
    // list's region is wide enough for both, from `besideFrom`'s container size.
    const filtersLayout = resource.table.filtersLayout;
    const hasFilters = resource.table.filters.length > 0;
    const beside = hasFilters ? besideFrom(filtersLayout) : null;
    const filtersSide = beside ? sidebarSide(filtersLayout) : null;
    const activeFilters = Object.keys(filters).length;
    // The View button holds the sort, the group, the columns and the saved views, and on a narrow list the filters.
    const sortable = shownColumns.some((column) => column.sortable);
    const managesColumns = resource.table.columns.some((column) => column.toggleable);
    const keepsViews = !!savedViews && !embedded;
    const hasView = sortable || tableGroups.length > 0 || managesColumns || keepsViews;
    const [viewOpen, setViewOpen] = useState<'narrow' | 'wide' | null>(null);
    // While records are selected, the selection bar takes the toolbar's place.
    const selecting = selection.allMatching || selected.length > 0;
    const filterProps = {
        table: resource.table,
        layout: filtersLayout,
        values: filters,
        labels,
        optionsUrl,
        onApply: applyFilters,
        onReset: reset,
    };
    // The filters' place while their controls load: a row of them, as tall as a filter's label and control.
    const filtersLoading = <Skeleton aria-hidden="true" className="h-16 w-full" />;
    const visibleColumns = table.getVisibleLeafColumns().length;
    const rowsByKey = new Map(shownRows.map((row) => [row.id, row]));
    const emptyActions = actionsOf(headerActions)
        .filter((action) => resource.table.emptyStateActions?.includes(action.name))
        // The page's header holds the actions' shortcuts.
        .map((action) => ({ ...action, keyBindings: undefined }));

    // The heading over each group of columns, which spans its columns that show side by side, and a cell over each
    // column outside a group, which keeps its place among the pinned ones.
    const columnGroups = new Map(
        (resource.table.columnGroups ?? []).flatMap((group) => group.columns.map((name) => [name, group] as const)),
    );
    const groupSpans: GroupSpan[] = [];
    if (columnGroups.size > 0 && !cards) {
        for (const { column } of table.getHeaderGroups()[0]?.headers ?? []) {
            const group = columnGroups.get(column.id);
            const last = groupSpans.at(-1);
            if (group && last?.group === group) last.columns += 1;
            else groupSpans.push({ id: column.id, group, column, columns: 1 });
        }
    }

    const empty = (
        <Suspense>
            <DataTableEmpty
                resource={resource}
                narrowed={narrowed}
                createUrl={canCreate && !embedded && !editInModal ? `${base}/create` : null}
                actions={
                    emptyActions.length > 0 && (
                        <ResourceHeaderActions resource={resource} actions={emptyActions} states={toolbarStates} />
                    )
                }
                onReset={reset}
            />
        </Suspense>
    );

    /** Cards of placeholders in the place of the records, while a visit loads them or their cards' code loads. */
    const cardsLoading = (
        <div role="status" className="flex flex-col gap-3">
            <span className="sr-only">{t('table.loading', { label: resource.pluralModelLabel })}</span>
            {Array.from({ length: SKELETON_ROWS }, (_, index) => (
                <Skeleton key={index} className="h-24 rounded-lg" />
            ))}
        </div>
    );

    /**
     * The rows or cards of a list that scrolls infinitely, which load the next page as their end shows. The scroll comes
     * with the table's own code: a lazy one would mount the rows again once it loaded, taking the focus out of them.
     */
    const scrolled = (content: ReactNode) =>
        infinite ? <DataTableScroll props={RECORD_PROPS}>{content}</DataTableScroll> : content;

    const heading = resource.table.heading;

    /** The View button and what it opens, with the filters too on a narrow list, whose button counts those that apply. */
    const view = (place: 'narrow' | 'wide', className?: string) => (
        <Popover
            open={viewOpen === place}
            onOpenChange={(open) => setViewOpen(open ? place : null)}
            presentation={narrow ? 'sheet' : 'popover'}
        >
            <PopoverTrigger render={<Button variant="outline" className={className} />}>
                <Settings2Icon aria-hidden="true" />
                {t('table.view')}
                {place === 'narrow' && activeFilters > 0 && (
                    <>
                        <span className="filter-count" aria-hidden="true">
                            {activeFilters}
                        </span>
                        <span className="sr-only">{t('table.filters.active', { count: activeFilters })}</span>
                    </>
                )}
            </PopoverTrigger>
            <PopoverContent align="end" className="responsive-dialog w-80 max-w-(--available-width) p-4">
                <Suspense fallback={<Skeleton aria-hidden="true" className="h-32 w-full" />}>
                    <DataTableView
                        columns={shownColumns}
                        sort={query.sort}
                        defaultSort={defaultLevels(resource.table)}
                        onSort={sortBy}
                        groups={tableGroups}
                        group={query.group}
                        onGroup={(group) => visit({ [GROUP]: groupParam(resource.table, group), page: undefined })}
                        columnManager={
                            managesColumns
                                ? {
                                      columns: resource.table.columns,
                                      layout,
                                      defaultLayout: tableLayout,
                                      managerLayout: resource.table.columnManagerLayout ?? undefined,
                                      managerColumns: resource.table.columnManagerColumns ?? undefined,
                                      measure: widthOf,
                                      onApply: setLayout,
                                  }
                                : undefined
                        }
                        savedViews={
                            keepsViews && savedViews
                                ? {
                                      views: savedViews,
                                      base,
                                      layout,
                                      onApply: (url) => router.visit(url, visitOptions),
                                      onLayout: setLayout,
                                  }
                                : undefined
                        }
                        filters={
                            place === 'narrow' ? { ...filterProps, onApplied: () => setViewOpen(null) } : undefined
                        }
                    />
                </Suspense>
            </PopoverContent>
        </Popover>
    );

    const listBody = (
        <>
            {/*
             * The toolbar, on one row at every width: the search, the toolbar's actions, which move into a "More" menu
             * as the row narrows, then the Filters and View buttons, or on a narrow list a View button that holds the
             * filters too. While records are selected, the selection bar takes the row's place, at the row's own
             * height, one control high, so that nothing under it moves.
             */}
            <div className="flex min-h-(--control-h) min-w-0 items-center gap-2">
                {!selecting && resource.table.searchable && (
                    <div className="relative min-w-0 flex-1 basis-40 @md/list:max-w-sm">
                        <AliasedIcon
                            alias="tablesSearchField"
                            fallback={SearchIcon}
                            className="absolute start-2.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground"
                        />
                        <Input
                            {...searchInput(LIST_SEARCH)}
                            placeholder={searchPlaceholder(resource.table, t, panel.locale)}
                            aria-label={t('table.search')}
                            maxLength={1000}
                            className="ps-8"
                        />
                    </div>
                )}
                {/* Rendered on every page, since a selection made on another page outlives this one's rows. */}
                {(resource.table.toolbarActions.length > 0 || resource.table.selectable) && (
                    <Suspense fallback={selecting && <div aria-hidden="true" className="selection-bar flex-1" />}>
                        <DataTableBulkBar
                            table={table}
                            selection={selection}
                            resource={resource}
                            records={records}
                            query={query}
                            base={embedded?.url ?? base}
                            runner={embedded?.runner ?? listRunner}
                            states={toolbarStates}
                            versions={recordVersions}
                            onDeselected={() => tableElement.current?.caption?.focus()}
                        />
                    </Suspense>
                )}
                {/* Hidden rather than gone while records are selected, so that the polling goes on. */}
                <div className={cn('ms-auto flex shrink-0 items-center gap-2', selecting && 'hidden')}>
                    {live && panel.broadcasting && (
                        <Suspense>
                            <DataTableLive
                                resource={resource.slug}
                                auto={!!live.auto}
                                only={[...RECORD_PROPS, 'tabCounts']}
                                reset={infinite ? RECORD_PROPS : undefined}
                            />
                        </Suspense>
                    )}
                    {!!polling && (
                        <Suspense>
                            <DataTablePolling
                                interval={polling}
                                only={embedded ? [embedded.prop] : [...RECORD_PROPS, 'tabCounts']}
                                reset={infinite ? RECORD_PROPS : undefined}
                                toggle={!!resource.table.pollingToggle}
                                storageKey={userStorageKey('polling', { auth, panel }, base)}
                                held={scrolledOn}
                            />
                        </Suspense>
                    )}
                    {hasFilters && (
                        <div
                            className={cn(
                                'flex',
                                hasView && 'hidden @md/list:flex',
                                beside === '3xl' && '@3xl/list:hidden',
                                beside === '4xl' && '@4xl/list:hidden',
                            )}
                        >
                            <FiltersTrigger {...filterProps} sheet={narrow} />
                        </div>
                    )}
                    {hasView && view('wide', hasFilters ? 'hidden @md/list:flex' : undefined)}
                    {hasView && hasFilters && view('narrow', '@md/list:hidden')}
                </div>
            </div>

            {columnSearches.length > 0 && (
                <div className="flex flex-wrap items-center gap-2">
                    {columnSearches.map((column) => (
                        <Input
                            key={column.name}
                            {...searchInput(column.name)}
                            placeholder={t('table.search_column', { label: column.label })}
                            aria-label={t('table.search_column', { label: column.label })}
                            maxLength={1000}
                            className="max-w-48 min-w-0 flex-1 basis-32"
                        />
                    ))}
                </div>
            )}

            {beside === '3xl' && filtersLayout !== 'belowContent' && (
                <div className="hidden @3xl/list:block">
                    <Suspense fallback={filtersLoading}>
                        <FiltersPanel {...filterProps} />
                    </Suspense>
                </div>
            )}

            {resource.table.filters.some((filter) => filters[filter.name] !== undefined) && (
                <Suspense>
                    <FilterIndicators
                        filters={resource.table.filters}
                        values={filters}
                        labels={labels}
                        indicators={filterIndicators ?? undefined}
                        onChange={changeFilter}
                        onReset={reset}
                    />
                </Suspense>
            )}

            {scrolled(
                cards ? (
                    <RowsContext value={rowsContext}>
                        {rows.length ? (
                            <Suspense fallback={cardsLoading}>
                                {runs.map((run, index) => (
                                    <Fragment key={run.group ? groupId(run.group) : `rows-${index}`}>
                                        {run.group && <DataTableGroupHeading {...groupProps(run.group)} />}
                                        {!isCollapsed(run.group) && (
                                            <DataTableCards
                                                label={
                                                    run.group
                                                        ? groupTitle(run.group, groupSpec, t, formattingLocale)
                                                        : (heading ?? resource.navigationLabel)
                                                }
                                                records={run.rows.map((row) => row.original)}
                                                recordKey={key}
                                                columns={shownColumns}
                                                layout={columnsLayout}
                                                grid={resource.table.contentGrid}
                                                linkColumn={linkColumn}
                                                cell={(column, record) => (
                                                    <DataCell
                                                        column={column}
                                                        value={record[column.name]}
                                                        record={record}
                                                    />
                                                )}
                                                leading={(record) => {
                                                    const row = rowsByKey.get(key(record));
                                                    return row?.getCanSelect() ? <SelectRowCheckbox row={row} /> : null;
                                                }}
                                                trailing={(record) => (
                                                    <>
                                                        {expands && rowsContext.expandToggle(record)}
                                                        {rowsContext.actions(record)}
                                                    </>
                                                )}
                                                below={(record) =>
                                                    expanded[key(record)] && expansionOf(record, key(record))
                                                }
                                                cardProps={(record) => {
                                                    const row = rowsByKey.get(key(record));
                                                    return {
                                                        'data-state': row?.getIsSelected() ? 'selected' : undefined,
                                                        className: cn(
                                                            rowTint(record, 0),
                                                            clicks(record, !!row?.getCanSelect()) && 'cursor-pointer',
                                                        ),
                                                    };
                                                }}
                                                onClick={(event, record) =>
                                                    clickRow(event, record, () =>
                                                        rowsByKey.get(key(record))?.toggleSelected(),
                                                    )
                                                }
                                                loading={loading}
                                            />
                                        )}
                                    </Fragment>
                                ))}
                            </Suspense>
                        ) : loading ? (
                            cardsLoading
                        ) : (
                            <div className="rounded-lg border">{empty}</div>
                        )}
                    </RowsContext>
                ) : (
                    /*
                     * Its own stacking context, which keeps the pinned cells and the header under the page's top bar,
                     * and the container whose size shows the columns that show from one.
                     */
                    <div
                        ref={frame}
                        data-halogen-density={layout.density}
                        className="group/table @container relative isolate overflow-hidden rounded-lg border"
                    >
                        {!startEdge && <ScrollShadow side="start" />}
                        {!endEdge && <ScrollShadow side="end" />}
                        <Table
                            ref={tableRef}
                            aria-busy={loading}
                            className={cn(resource.table.columnBorders && COLUMN_BORDERS)}
                        >
                            {/* Named for assistive technology, and where the focus lands when no row is left to take it. */}
                            <caption tabIndex={-1} className="sr-only">
                                {heading ?? resource.navigationLabel}
                            </caption>
                            <TableHeader ref={head} className="relative z-2 bg-muted">
                                {groupSpans.length > 0 && (
                                    <TableRow className="hover:bg-transparent">
                                        {groupSpans.map((span) =>
                                            span.group ? (
                                                <TableHead
                                                    key={span.id}
                                                    colSpan={span.columns}
                                                    scope="colgroup"
                                                    className={cn(
                                                        'border-b',
                                                        ALIGNMENTS[span.group.alignment ?? 'center'],
                                                        span.group.wrapHeader && 'whitespace-normal',
                                                    )}
                                                >
                                                    {span.group.label}
                                                </TableHead>
                                            ) : (
                                                <td
                                                    key={span.id}
                                                    aria-hidden
                                                    {...pinnedProps(span.column)}
                                                    className={pinnedClassName(span.column, 'z-1', 'bg-muted')}
                                                    style={pinnedInset(span.column)}
                                                />
                                            ),
                                        )}
                                    </TableRow>
                                )}
                                {table.getHeaderGroups().map((group) => (
                                    <TableRow key={group.id}>
                                        {group.headers.map((header) => {
                                            const column = schemaColumns.get(header.column.id);
                                            const content = header.isPlaceholder ? null : header.column.getCanSort() ? (
                                                <Button
                                                    variant="ghost"
                                                    size="sm"
                                                    className={column?.alignment === 'end' ? '-me-2' : '-ms-2'}
                                                    onClick={header.column.getToggleSortingHandler()}
                                                >
                                                    <table.FlexRender header={header} />
                                                    <SortIcon direction={header.column.getIsSorted()} />
                                                    {/* Each level's place in the sort, for the eye: ARIA gives
                                                `aria-sort` to one header at a time, the first level's. */}
                                                    {sorting.length > 1 && header.column.getIsSorted() && (
                                                        <span
                                                            aria-hidden="true"
                                                            className="text-xs text-muted-foreground tabular-nums"
                                                        >
                                                            {header.column.getSortIndex() + 1}
                                                        </span>
                                                    )}
                                                </Button>
                                            ) : (
                                                <table.FlexRender header={header} />
                                            );
                                            return (
                                                <TableHead
                                                    key={header.id}
                                                    data-column={column ? header.column.id : undefined}
                                                    {...pinnedProps(header.column)}
                                                    className={cn(
                                                        header.column.id === SELECT
                                                            ? SELECT_CELL
                                                            : columnClassName(column),
                                                        column?.wrapHeader && 'whitespace-normal',
                                                        pinnedClassName(header.column, 'z-1', 'bg-muted'),
                                                    )}
                                                    style={cellStyle(header.column)}
                                                    aria-sort={
                                                        header.column.getCanSort()
                                                            ? ariaSort(
                                                                  header.column.getSortIndex() === 0 &&
                                                                      header.column.getIsSorted(),
                                                              )
                                                            : undefined
                                                    }
                                                >
                                                    <Fixed width={column && fixedWidth(header.column)}>
                                                        {content}
                                                        {column?.headerTooltip && (
                                                            <Suspense>
                                                                <HeaderTooltip text={column.headerTooltip} />
                                                            </Suspense>
                                                        )}
                                                    </Fixed>
                                                </TableHead>
                                            );
                                        })}
                                    </TableRow>
                                ))}
                            </TableHeader>
                            {/* While a visit loads the next records, the rows stay, dimmed, rather than jump to placeholders. */}
                            <TableBody
                                className={cn(loading && 'opacity-60 transition-opacity duration-(--duration-fast)')}
                                onKeyDown={navigation.onKeyDown}
                            >
                                <RowsContext value={rowsContext}>
                                    {rows.length ? (
                                        runs.map((run, runIndex) => (
                                            <Fragment key={run.group ? groupId(run.group) : `rows-${runIndex}`}>
                                                {run.group && (
                                                    <Suspense
                                                        fallback={
                                                            <TableRow className="hover:bg-transparent">
                                                                <TableCell
                                                                    colSpan={visibleColumns}
                                                                    className="h-10 bg-inset"
                                                                >
                                                                    {groupTitle(
                                                                        run.group,
                                                                        groupSpec,
                                                                        t,
                                                                        formattingLocale,
                                                                    )}
                                                                </TableCell>
                                                            </TableRow>
                                                        }
                                                    >
                                                        <DataTableGroupRow
                                                            columns={visibleColumns}
                                                            {...groupProps(run.group)}
                                                        />
                                                    </Suspense>
                                                )}
                                                {!isCollapsed(run.group) &&
                                                    run.rows.map((row) => {
                                                        const index = rowIndexes.get(row.id) ?? 0;
                                                        const tint = rowTint(row.original, index);
                                                        const shown = expands && expanded[row.id];
                                                        return (
                                                            <Fragment key={row.id}>
                                                                {/* The row whose link was followed shows as chosen while its page loads.
                                                The row takes the focus, which the arrow keys move along the rows. */}
                                                                <TableRow
                                                                    data-record-row=""
                                                                    data-state={
                                                                        row.getIsSelected() ? 'selected' : undefined
                                                                    }
                                                                    aria-selected={
                                                                        row.getCanSelect()
                                                                            ? row.getIsSelected()
                                                                            : undefined
                                                                    }
                                                                    {...navigation.rowProps(index)}
                                                                    onMouseDown={(event) =>
                                                                        clickRow(event, row.original, () =>
                                                                            row.toggleSelected(),
                                                                        )
                                                                    }
                                                                    onMouseUp={(event) =>
                                                                        clickRow(event, row.original, () =>
                                                                            row.toggleSelected(),
                                                                        )
                                                                    }
                                                                    onClick={(event) =>
                                                                        clickRow(event, row.original, () =>
                                                                            row.toggleSelected(),
                                                                        )
                                                                    }
                                                                    // At least the density's row height.
                                                                    className={cn(
                                                                        'group/row h-row outline-none focus-visible:outline-2 focus-visible:outline-solid focus-visible:-outline-offset-2 focus-visible:outline-ring has-[[data-row-link]]:cursor-pointer',
                                                                        ROW_STATES,
                                                                        tint,
                                                                        clicks(row.original, row.getCanSelect()) &&
                                                                            'cursor-pointer',
                                                                    )}
                                                                >
                                                                    {row.getVisibleCells().map((cell) => (
                                                                        <TableCell
                                                                            key={cell.id}
                                                                            data-column={
                                                                                schemaColumns.has(cell.column.id)
                                                                                    ? cell.column.id
                                                                                    : undefined
                                                                            }
                                                                            {...pinnedProps(cell.column)}
                                                                            className={cn(
                                                                                cellClassName(cell.column),
                                                                                pinnedClassName(
                                                                                    cell.column,
                                                                                    'z-1',
                                                                                    cn(PINNED_CELL, tint),
                                                                                ),
                                                                            )}
                                                                            style={cellStyle(cell.column)}
                                                                        >
                                                                            <Fixed
                                                                                width={
                                                                                    schemaColumns.has(cell.column.id)
                                                                                        ? fixedWidth(cell.column)
                                                                                        : undefined
                                                                                }
                                                                            >
                                                                                <table.FlexRender cell={cell} />
                                                                            </Fixed>
                                                                        </TableCell>
                                                                    ))}
                                                                </TableRow>
                                                                {shown && (
                                                                    <TableRow className="hover:bg-transparent">
                                                                        <TableCell
                                                                            colSpan={visibleColumns}
                                                                            className="p-0"
                                                                        >
                                                                            {expansionOf(row.original, row.id)}
                                                                        </TableCell>
                                                                    </TableRow>
                                                                )}
                                                            </Fragment>
                                                        );
                                                    })}
                                            </Fragment>
                                        ))
                                    ) : loading ? (
                                        <SkeletonRows
                                            rows={SKELETON_ROWS}
                                            columns={visibleColumns}
                                            label={t('table.loading', {
                                                label: resource.pluralModelLabel,
                                            })}
                                        />
                                    ) : (
                                        <TableRow className="hover:bg-transparent">
                                            <TableCell colSpan={visibleColumns} className="whitespace-normal">
                                                {empty}
                                            </TableCell>
                                        </TableRow>
                                    )}
                                </RowsContext>
                            </TableBody>
                        </Table>
                    </div>
                ),
            )}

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
                    onChange={visit}
                />
            )}

            {beside && filtersLayout === 'belowContent' && (
                <div className="hidden @3xl/list:block">
                    <Suspense fallback={filtersLoading}>
                        <FiltersPanel {...filterProps} />
                    </Suspense>
                </div>
            )}
        </>
    );
    // A sidebar of filters sits before or after the list where its region holds both, and behind the Filters button in
    // a narrower one.
    const list = (
        <div className={cn('flex min-w-0 flex-col gap-4', filtersSide && '@4xl/list:flex-row @4xl/list:items-start')}>
            {filtersSide && (
                <aside
                    aria-label={t('table.filters.label')}
                    className={cn('hidden w-aside shrink-0 @4xl/list:block', filtersSide === 'end' && 'order-last')}
                >
                    <Suspense fallback={filtersLoading}>
                        <FiltersPanel {...filterProps} />
                    </Suspense>
                </aside>
            )}
            <div className="flex min-w-0 flex-1 flex-col gap-4">{listBody}</div>
        </div>
    );
    const tabbed = tabs.length > 0 && tab !== undefined;
    const tabId = (name: string) => `${tableId}-tab-${encodeURIComponent(name)}`;

    return (
        <div data-halogen-table="" className="@container/list flex min-w-0 flex-col gap-4">
            {keepsViews && savedViews && (
                <Suspense>
                    <SavedViewLayout views={savedViews} onLayout={setLayout} />
                </Suspense>
            )}
            {(heading || resource.table.description) && (
                <div className="flex flex-col gap-1">
                    {heading && <h2 className="font-medium">{heading}</h2>}
                    {resource.table.description && (
                        <p className="text-sm text-muted-foreground">{resource.table.description}</p>
                    )}
                </div>
            )}
            {/* The tabs load beside the list, never around it, so that the list stays mounted as they do. */}
            {!embedded && <RenderHook hook="listRecordsTabsStart" />}
            {tabbed && (
                <Suspense
                    fallback={<Skeleton aria-hidden="true" className="h-9 w-64 max-w-full pointer-coarse:h-12" />}
                >
                    <DataTableTabs
                        tabs={tabs}
                        value={tab}
                        counts={tabCounts ?? undefined}
                        label={resource.navigationLabel}
                        tabId={tabId}
                        panelId={`${tableId}-panel`}
                        onChange={(name) => visit({ tab: name, page: undefined })}
                    />
                </Suspense>
            )}
            {!embedded && <RenderHook hook="listRecordsTabsEnd" />}
            {tabbed ? (
                <div role="tabpanel" id={`${tableId}-panel`} aria-labelledby={tabId(tab)} className="flex flex-col">
                    {list}
                </div>
            ) : (
                list
            )}
            {!embedded && listRunner.modal}
            {preview && (
                <Suspense>
                    <ViewModal
                        url={preview.url}
                        open={preview.open}
                        onOpenChange={(open) => setPreview({ ...preview, open })}
                        finalFocus={() => null}
                        onClosed={() => setPreview(null)}
                    />
                </Suspense>
            )}
        </div>
    );
}

/** A heading over a group of columns, or the cell over a column outside a group, in the header's first row. */
type GroupSpan = {
    id: string;
    group: ColumnGroup | undefined;
    column: TableColumn;
    columns: number;
};

/** A column of the table, with its features. */
type TableColumn = TanStackColumn<ListFeatures, ResourceRecord, unknown>;

/**
 * A body row's surface in each of its states, opaque, which replaces the registry row's translucent hover and its grey
 * selection, so that the pinned cells can take it.
 */
const ROW_STATES =
    'hover:bg-inset has-aria-expanded:bg-inset data-[state=selected]:bg-primary-subtle has-[[data-loading]]:bg-primary-subtle';

/**
 * The surface of a pinned body cell, which covers the cells that scroll under it: the page's, or its row's own while
 * the row is in one of `ROW_STATES`, so the whole row shows one state.
 */
const PINNED_CELL =
    'bg-background group-hover/row:bg-inherit group-has-aria-expanded/row:bg-inherit group-data-[state=selected]/row:bg-inherit group-has-[[data-loading]]/row:bg-inherit';

/**
 * The shadow that the edge of the pinned columns casts on the side the others scroll under, while some are there: a
 * gradient beyond the cell, which follows the reading direction.
 */
const PIN_EDGE = {
    start: 'after:pointer-events-none after:absolute after:inset-y-0 after:start-full after:w-3 after:bg-linear-to-r after:from-overlay/25 after:opacity-0 after:transition-opacity after:duration-(--duration-fast) rtl:after:bg-linear-to-l group-data-[scrolled-start]/table:after:opacity-100',
    end: 'after:pointer-events-none after:absolute after:inset-y-0 after:end-full after:w-3 after:bg-linear-to-l after:from-overlay/25 after:opacity-0 after:transition-opacity after:duration-(--duration-fast) rtl:after:bg-linear-to-r group-data-[scrolled-end]/table:after:opacity-100',
};

/**
 * The shadow at a side of a table that has no pinned columns there, while columns are scrolled out of view past it.
 */
function ScrollShadow({ side }: { side: 'start' | 'end' }) {
    return (
        <div
            aria-hidden
            className={cn(
                'pointer-events-none absolute inset-y-0 z-3 w-3 opacity-0 transition-opacity duration-(--duration-fast)',
                side === 'start'
                    ? 'start-0 bg-linear-to-r from-overlay/25 rtl:bg-linear-to-l group-data-[scrolled-start]/table:opacity-100'
                    : 'end-0 bg-linear-to-l from-overlay/25 rtl:bg-linear-to-r group-data-[scrolled-end]/table:opacity-100',
            )}
        />
    );
}

/** Where a pinned column's cells stick: past the pinned columns before them, which `usePinnedOffsets` measures. */
function pinnedInset(column: TableColumn): CSSProperties {
    const side = column.getIsPinned();
    if (!side) return {};
    const offset = `var(--pin-${side}-${column.getPinnedIndex()}, 0px)`;
    return side === 'start' ? { insetInlineStart: offset } : { insetInlineEnd: offset };
}

/**
 * Measures where each pinned column of the table in `box` sticks, the widths of the pinned columns before it on its
 * side, into the box's `--pin-start-<index>` and `--pin-end-<index>` properties. The columns size to their content, so
 * their widths are only known once they render: a `ResizeObserver` on the box, its table and the pinned headers
 * measures them again as any of them changes, and a box mounted anew, as the table is after a lazy part above it
 * loads, is measured as it mounts. `key` names the pinned columns, whose change measures them anew.
 */
function usePinnedOffsets(box: HTMLDivElement | null, key: string) {
    useLayoutEffect(() => {
        if (!box) return;
        const measure = () => {
            for (const side of ['start', 'end'] as const) {
                const heads = [...box.querySelectorAll<HTMLElement>(`thead th[data-pinned="${side}"]`)];
                if (side === 'end') heads.reverse();
                let offset = 0;
                for (const head of heads) {
                    box.style.setProperty(`--pin-${side}-${head.dataset.pinIndex}`, `${offset}px`);
                    offset += head.getBoundingClientRect().width;
                }
            }
        };
        const observer = new ResizeObserver(measure);
        observer.observe(box);
        if (box.firstElementChild) observer.observe(box.firstElementChild);
        for (const head of box.querySelectorAll('thead th[data-pinned]')) observer.observe(head);
        measure();
        return () => observer.disconnect();
    }, [box, key]);
}

/**
 * Keeps the header of the table in `box` in view as the page scrolls past the table, under the page's sticky top bar,
 * while the table scrolls sideways in the box, which a sticky header can't do: a sticky element sticks within its
 * nearest scrolling box, which the box is. The header moves down by as much as the table's top has gone under the
 * bar, and no further than the table's last row.
 */
function useStickyHeader(box: HTMLDivElement | null, head: RefObject<HTMLTableSectionElement | null>) {
    useEffect(() => {
        const header = head.current;
        if (!box || !header) return;
        const bar = box.closest('main')?.querySelector<HTMLElement>(':scope > header');
        let frame = 0;
        const update = () => {
            frame = 0;
            const top = bar ? bar.getBoundingClientRect().bottom : 0;
            const bounds = box.getBoundingClientRect();
            const offset = Math.max(0, Math.min(top - bounds.top, bounds.height - header.offsetHeight));
            header.style.transform = offset > 0 ? `translateY(${offset}px)` : '';
        };
        const schedule = () => {
            frame ||= requestAnimationFrame(update);
        };
        // Any box that scrolls may move the table, so the capture of every scroll on the page.
        window.addEventListener('scroll', schedule, {
            capture: true,
            passive: true,
        });
        window.addEventListener('resize', schedule, { passive: true });
        update();
        return () => {
            cancelAnimationFrame(frame);
            window.removeEventListener('scroll', schedule, { capture: true });
            window.removeEventListener('resize', schedule);
        };
    }, [box]);
}

/**
 * Marks `frame` with `data-scrolled-start` while the table in `box` has columns scrolled out of view at its start, and
 * `data-scrolled-end` at its end, which show the shadows over the columns that scroll. A `ResizeObserver` on the box
 * and its table updates them as either changes, and a box mounted anew is measured as it mounts. The scroll position
 * is negative from the start in a right-to-left page.
 */
function useScrollEdges(frame: RefObject<HTMLDivElement | null>, box: HTMLDivElement | null) {
    useEffect(() => {
        const edges = frame.current;
        if (!box || !edges) return;
        const update = () => {
            const scrolled = Math.abs(box.scrollLeft);
            edges.toggleAttribute('data-scrolled-start', scrolled > 0);
            edges.toggleAttribute('data-scrolled-end', scrolled + box.clientWidth < box.scrollWidth - 1);
        };
        const observer = new ResizeObserver(update);
        observer.observe(box);
        if (box.firstElementChild) observer.observe(box.firstElementChild);
        box.addEventListener('scroll', update, { passive: true });
        update();
        return () => {
            observer.disconnect();
            box.removeEventListener('scroll', update);
        };
    }, [box]);
}

/** What a row's cells need beyond their column and record, which changes with each visit while the columns don't. */
type RowsContextValue = {
    target: (record: ResourceRecord) => RowTarget | null;
    /** Selects or deselects the row `id`, or with `range`, the rows from the one clicked last to it, as a shift-click does. */
    selectRow: (id: string, selected: boolean, range: boolean) => void;
    /** The column whose cells hold their rows' links (see `rowLinkColumn`). */
    linkColumn: string | undefined;
    /** The column of the rows' titles, which stays in view as the others scroll, at a width that leaves them room. */
    title: string | undefined;
    actions: (record: ResourceRecord) => ReactNode;
    panelPath: string;
    /** Whether the rows' links take the focus themselves, as a card's do, which has no row to take it. */
    focusableLinks: boolean;
    /** Whether the rows' links open in a new tab. */
    newTab: boolean;
    /** Where an editable column's cell of `record` writes, or `null` where the user may not change the record. */
    edit: (record: ResourceRecord, column: Column) => CellEdit | null;
    /** The record action named `name` that a click on a column's value runs, unless the record doesn't offer it. */
    columnAction: (
        record: ResourceRecord,
        name: string,
    ) => { label: string; run: (trigger: HTMLElement) => void } | null;
    expandToggle: (record: ResourceRecord) => ReactNode;
};
const RowsContext = createContext<RowsContextValue | null>(null);

/**
 * A cell of a schema column, which holds the link to its row's page in the row's link column. The row takes the focus,
 * and Enter on it follows the link, as a click elsewhere in the row does. A column's value that runs an action is that
 * action's button, and a column `without_click` keeps a click on it from doing what a click on its row does.
 */
function DataCell({ column, value, record }: { column: Column; value: unknown; record: ResourceRecord }) {
    const rows = use(RowsContext)!;
    const target = rows.target(record);
    const action = typeof column.action === 'string' ? rows.columnAction(record, column.action) : null;
    const wrap = action
        ? (content: ReactNode) => (
              <button
                  type="button"
                  className="cursor-pointer rounded-sm text-start hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
                  onClick={(event) => action.run(event.currentTarget)}
              >
                  {content}
                  <span className="sr-only">: {action.label}</span>
              </button>
          )
        : target && column.name === rows.linkColumn
          ? (content: ReactNode) => (
                <RowLink
                    target={target}
                    panelPath={rows.panelPath}
                    focusable={rows.focusableLinks}
                    newTab={rows.newTab}
                >
                    {content}
                </RowLink>
            )
          : undefined;
    const editable = isEditableColumn(column);
    const cell = (
        <ColumnCell
            column={column}
            value={value}
            record={record}
            link={wrap}
            edit={editable ? rows.edit(record, column) : undefined}
        />
    );
    const kept = column.withoutClick === true || editable ? <div data-without-click="">{cell}</div> : cell;
    if (column.name !== rows.title) return kept;
    // The title's width keeps to the side of the cell that the column aligns its content to, as its header does.
    return (
        <div className={cn('max-w-48 truncate @3xl:max-w-80', TITLE_ALIGNMENTS[column.alignment ?? 'start'])}>
            {kept}
        </div>
    );
}

function ActionsCell({ record }: { record: ResourceRecord }) {
    return use(RowsContext)!.actions(record);
}

function ExpandCell({ record }: { record: ResourceRecord }) {
    return use(RowsContext)!.expandToggle(record);
}

type SelectableTable = {
    getIsAllPageRowsSelected: () => boolean;
    getIsSomePageRowsSelected: () => boolean;
    toggleAllPageRowsSelected: (value?: boolean) => void;
};
type SelectableRow = {
    id: string;
    getIsSelected: () => boolean;
    toggleSelected: (value?: boolean) => void;
};

function SelectPageCheckbox({ table }: { table: SelectableTable }) {
    const t = useTranslator();
    const all = table.getIsAllPageRowsSelected();
    return (
        <Checkbox
            aria-label={t('table.selection.select_page')}
            checked={all || (table.getIsSomePageRowsSelected() && 'indeterminate')}
            onCheckedChange={(checked) => table.toggleAllPageRowsSelected(checked === true)}
        />
    );
}

/** A row's checkbox, which a shift-click turns into a range's, from the row clicked last. */
function SelectRowCheckbox({ row }: { row: SelectableRow }) {
    const t = useTranslator();
    const rows = use(RowsContext)!;
    return (
        <Checkbox
            aria-label={t('table.selection.select_row')}
            checked={row.getIsSelected()}
            onCheckedChange={(checked, details) =>
                rows.selectRow(row.id, checked === true, isShiftEvent(details.event))
            }
        />
    );
}

function isShiftEvent(event: Event | undefined) {
    return event instanceof MouseEvent || event instanceof KeyboardEvent ? event.shiftKey : false;
}

/** The horizontal padding of a cell, which a column's fixed width includes. */
const CELL_PADDING = 24;

/** A cell grows to fit its content, so the content of a column of a fixed width is cut at that width. */
function Fixed({ width, children }: { width: number | undefined; children: ReactNode }) {
    if (width === undefined) return children;
    return (
        <div className="truncate" style={{ maxWidth: width - CELL_PADDING }}>
            {children}
        </div>
    );
}

/** Rows of placeholders in the place of the records, while a visit loads the list's next ones. */
function SkeletonRows({ rows, columns, label }: { rows: number; columns: number; label: string }) {
    return Array.from({ length: rows }, (_, row) => (
        <TableRow key={row} aria-hidden={row > 0 ? true : undefined} className="hover:bg-transparent">
            {Array.from({ length: columns }, (_, column) => (
                <TableCell key={column}>
                    <Skeleton className="h-4 w-full max-w-48" />
                    {row === 0 && column === 0 && <span className="sr-only">{label}</span>}
                </TableCell>
            ))}
        </TableRow>
    ));
}

/** The page's address without the query string keys of the table under `namespace`, which a visit then sets. */
function withoutNamespace(namespace: string) {
    const url = new URL(window.location.href);
    const kept = new URLSearchParams([...url.searchParams].filter(([key]) => !key.startsWith(`${namespace}[`)));
    const query = kept.toString();
    return query ? `${url.pathname}?${query}` : url.pathname;
}

/** A table's query string keys under `namespace`: `page` is `posts[page]`, and `filter[status]` `posts[filter][status]`. */
function namespaced(namespace: string, params: Params) {
    return Object.fromEntries(
        Object.entries(params).map(([key, value]) => {
            const bracket = key.indexOf('[');
            const [name, rest] = bracket < 0 ? [key, ''] : [key.slice(0, bracket), key.slice(bracket)];
            return [`${namespace}[${name}]${rest}`, value];
        }),
    );
}

/** Whether a filter filters the list while its query string sets no filter. */
function hasDefault(filter: Filter) {
    return filter.default !== undefined;
}

/** Whether no list has rendered since the browser loaded the document. */
let firstList = true;

/**
 * Whether the list renders as the page that the browser loaded, rather than after a visit from another page. Only
 * the first list that renders after the load can be.
 */
function isDocumentLoad() {
    const [load] = performance.getEntriesByType('navigation');
    const loaded = firstList && load?.name === window.location.href;
    firstList = false;
    return loaded;
}

/**
 * The classes of a column's header and cells: its alignment, from which container size it shows, and the width that a
 * column that grows takes from the others.
 */
function columnClassName(column: Column | undefined) {
    if (!column) return undefined;
    return cn(
        column.alignment && ALIGNMENTS[column.alignment],
        column.visibleFrom && VISIBLE_FROM[column.visibleFrom],
        column.grow && 'w-full',
    );
}

/** Where a column's cells hold their content when it takes fewer lines than its row. */
function verticalAlignment(column: Column | undefined) {
    return column?.verticalAlignment ? VERTICAL_ALIGNMENTS[column.verticalAlignment] : undefined;
}

function ariaSort(direction: false | 'asc' | 'desc') {
    if (direction === 'asc') return 'ascending';
    if (direction === 'desc') return 'descending';
    return 'none';
}

/**
 * Whether a cell may be a link: one with its own button, such as a copyable text's, the trigger of a text's tooltip or
 * a value that runs an action, can't hold one, nor can rendered HTML, whose own links a link can't hold, nor a column
 * whose clicks the row doesn't take.
 */
function isLinkable(column: Column) {
    return (
        column.copyable !== true &&
        !column.tooltip &&
        column.html !== true &&
        !column.action &&
        column.withoutClick !== true &&
        !isEditableColumn(column)
    );
}

/**
 * The column whose cells hold their rows' links, of the `columns` that the table shows, so that a screen reader names
 * each row's one link after its record: the record's title column, or else the first text column, or else the first
 * column, of those that show on every screen and may hold a link.
 */
function rowLinkColumn(columns: Column[], titleAttribute: string | null | undefined) {
    const linkable = columns.filter(isLinkable);
    const everywhere = linkable.filter((column) => !column.visibleFrom);
    return (
        everywhere.find((column) => column.name === titleAttribute) ??
        everywhere.find((column) => column.component === 'TextColumn') ??
        everywhere[0] ??
        linkable[0]
    )?.name;
}

/** What a cell holds that a click works on, rather than following the row's link. */
const CONTROLS = 'a[href], button, input, select, textarea, label, [role=button], [role=checkbox], [tabindex]';

/**
 * A press, its release or a click elsewhere in a row's cells goes to the row's link, with its modifier keys, so that
 * the whole row is a target for a pointer while assistive technology lists one link (Inclusive Components' redundant
 * click): the press prefetches the link's page, and the release follows an Inertia link, as Inertia's `prefetch="click"`
 * visits on mouseup, while the click follows a plain one. A control of the cell's own, a column `without_click`, and a
 * release or a click that ends a selection of the row's text, keep theirs. A card forwards its clicks as a row does.
 */
function forwardToRowLink(event: ReactMouseEvent<HTMLElement>) {
    if (!isRowClick(event)) return;
    event.currentTarget.querySelector('a[data-row-link]')?.dispatchEvent(new MouseEvent(event.type, event.nativeEvent));
}

/**
 * Whether a press, a release or a click on a row's cell is the row's own: neither on a control of the cell's own, nor
 * on a column `without_click`, nor a release or a click that ends a selection of the row's text.
 */
function isRowClick(event: ReactMouseEvent<HTMLElement>) {
    const row = event.currentTarget;
    const target = event.target as Element;
    const cell = target.closest('[data-column]');
    const control = target.closest(CONTROLS);
    if (!cell || !row.contains(cell) || (control && cell.contains(control))) return false;
    if (target.closest('[data-without-click]')) return false;
    return event.type === 'mousedown' || document.getSelection()?.isCollapsed !== false;
}

/**
 * Where a row leads, and the cache tags of its prefetch, or the props of the page that it reloads alone, as a simple
 * resource's row does to open its modal, with no prefetch.
 */
type RowTarget = { url: string; cacheTags: string[]; only?: string[] };

type RowLinkProps = {
    target: RowTarget;
    panelPath: string;
    /** Whether the link takes the focus itself, as a card's does, rather than its row. */
    focusable: boolean;
    /** Whether the link opens in a new tab. */
    newTab: boolean;
    children: ReactNode;
};

/**
 * What names the record in a cell, as the link to its row's URL, out of the tab order where the row takes the focus. A
 * URL into the panel is an Inertia link that prefetches on mousedown, which a pointer sweeping across the rows never
 * starts; any other, and one that opens in a new tab, is a plain link, since it may lead to a page that isn't
 * Inertia's.
 */
function RowLink({ target, panelPath, focusable, newTab, children }: RowLinkProps) {
    const tabIndex = focusable ? undefined : -1;
    if (newTab || !isPanelUrl(target.url, panelPath))
        return (
            <a
                href={target.url}
                tabIndex={tabIndex}
                data-row-link=""
                {...(newTab ? { target: '_blank', rel: 'noopener noreferrer' } : {})}
            >
                {children}
            </a>
        );
    if (target.only)
        return (
            <Link
                href={target.url}
                only={target.only}
                preserveState
                preserveScroll
                tabIndex={tabIndex}
                data-row-link=""
            >
                {children}
            </Link>
        );
    return (
        <Link href={target.url} prefetch="click" cacheTags={target.cacheTags} tabIndex={tabIndex} data-row-link="">
            {children}
        </Link>
    );
}

function SortIcon({ direction }: { direction: false | 'asc' | 'desc' }) {
    if (direction === 'asc') return <ArrowUpIcon />;
    if (direction === 'desc') return <ArrowDownIcon />;
    return <ArrowUpDownIcon className="text-muted-foreground" />;
}

/** The key under which a row carries the color that the table's `record_color` gives its record. */
const RECORD_COLOR = '$color';

/** The color that the table's `record_color` gives `record`, if any. */
function recordColor(record: ResourceRecord): Color | undefined {
    const color = record[RECORD_COLOR];
    return typeof color === 'string' && Object.hasOwn(COLOR_CLASSES, color) ? (color as Color) : undefined;
}
