import type {
    ActionItem,
    BoardColumnRecords,
    BulkActionNames,
    FilterForm,
    FilterIndicator,
    RecordAbilities,
    RecordActionState,
    RecordActionStates,
    RecordGroup,
    RecordParents,
    Records,
    RecordUrls,
    RecordVersions,
    Resource,
    ResourceRecord,
    SavedViews,
    TableQuery,
} from '@halogenhq/core';
import type { EmbeddedRows, HeldSelection, ListParams } from '@halogenhq/core/table';
import type { ReactNode } from 'react';
import type { ActionRunner } from '@/components/actions/action-runner';
import type { FooterSummaries } from '@/components/table/data-table-summary';
import type { HeadingLevel } from '@/components/table/list-frame';

// A table that another page embeds keeps its state in the page's query string under `namespace`, as `posts[page]`,
// and reloads the page's prop `prop` alone.
export type EmbeddedTable = {
    namespace: string;
    prop: string;
    // On a card of its own, as a list, rather than on the embedding page's surface.
    isCard?: boolean;
    // On the card of the answer that holds it, whose lines its rows are.
    isOnCard?: boolean;
    // Whether the page's own actions take a row of their own above a narrow list's toolbar, as the words of a New button
    // or of a link do. Without it they fold into the toolbar.
    actionsAbove?: boolean;
    // Its place is narrow whatever the window, so a record is a line of its title and its badge.
    isNarrow?: boolean;
    withoutPagination?: boolean;
    // Which records these are, beside the heading of a table that has no pager to say it.
    range?: string;
    // No search, filters, View or chips: the table, its sort and its pages alone, as an answer in a narrow panel shows.
    withoutToolbar?: boolean;
    // What a click on a row opens. None for a table that chooses a record.
    rows?: EmbeddedRows;
    recordUrl: (record: ResourceRecord) => string;
    runnerFor: (record: ResourceRecord) => ActionRunner;
    url: string;
    runner: ActionRunner;
    // The embedding page's own actions for the table, as a relation manager's header actions: a toolbar that fills the
    // room it gets, between the search and Filters.
    actions?: ReactNode;
    source?: TableSource;
    choosing?: ChoosingTable;
    // The first line of its card, such as a relation manager's heading with its actions.
    header?: ReactNode;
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

export type DataTableProps = {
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
    boardColumns?: BoardColumnRecords[] | null;
    recordParents?: RecordParents | null;
    summaries?: FooterSummaries | null;
    filterForms?: Record<string, FilterForm> | null;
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
    // Which of its rows have something to expand to. All, unless it says.
    canExpand?: (record: ResourceRecord) => boolean;
};

export const NO_RECORD_URLS: RecordUrls = {};
export const NO_RECORD_ACTIONS: RecordActionStates = {};
export const NO_STATES: RecordActionStates[string] = {};
export const NO_BULK_ACTIONS: BulkActionNames = {};
export const NO_RECORD_VERSIONS: RecordVersions = {};
export const NO_QUERY_PROPS: string[] = [];
export const NO_ACTIONS: ActionItem[] = [];
