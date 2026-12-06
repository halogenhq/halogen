import type { FormDataConvertible } from '@inertiajs/core';
import type {
    DatabaseNotification,
    Flash,
    Icon,
    NavigationBadge,
    Panel,
    PanelUser,
    RecordActionState,
    Resource,
    SelectOption,
    Width,
} from './schema.gen';

export type ResourceRecord = Record<string, unknown>;

/**
 * The labels of the records that a record's relationship fields have chosen, by field, which the edit and View pages
 * preload: a `belongs_to_many` field's as the options of its records.
 */
export type OptionLabels = Record<string, string | SelectOption[]>;

/**
 * The URLs of the files that a record's file fields hold, by field and then by path, which the edit and View pages
 * preview them with. A private file's URL is signed, and expires.
 */
export type FileUrls = Record<string, Record<string, string>>;

/**
 * The props of a built-in field, which a plugin's field also takes: its built-in's props, its value in the form store
 * and the `onChange` that writes it, the id of its control, the ids that describe the control (its helper text and its
 * error), its error, and whether conditions disable it.
 */
export type FieldProps<C> = {
    component: C;
    value: FormDataConvertible;
    onChange: (value: FormDataConvertible) => void;
    onBlur?: () => void;
    id: string;
    ariaDescribedBy?: string;
    error?: string;
    disabled: boolean;
};

/**
 * An entry of a `Paginator`'s `links`: the previous page, a page, a gap with the label `...` and no `page`, or the
 * next page.
 */
export type PaginatorLink = {
    url: string | null;
    label: string;
    page?: number | null;
    active: boolean;
};

export type Paginator<T> = {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    from: number | null;
    to: number | null;
    links: PaginatorLink[];
};

/** The JSON of Laravel for Rust's `SimplePaginator`, which a table with `simple_paginate()` sends: no total. */
export type SimplePaginator<T> = {
    data: T[];
    current_page: number;
    per_page: number;
    from: number | null;
    to: number | null;
    next_page_url: string | null;
    prev_page_url: string | null;
};

/** The JSON of Laravel for Rust's `CursorPaginator`, which a table with `cursor_paginate()` sends. */
export type CursorPaginator<T> = {
    data: T[];
    per_page: number;
    next_cursor: string | null;
    prev_cursor: string | null;
};

/** A table's page of records: numbered with a total, numbered without one, or by cursor. */
export type Records = Paginator<ResourceRecord> | SimplePaginator<ResourceRecord> | CursorPaginator<ResourceRecord>;

/** A filter's value in the query string: one for `filter[name]`, or a list for a repeated `filter[name][]`. */
export type FilterValue = string | string[];

export type TableQuery = {
    search: string | null;
    sort: string | null;
    descending: boolean;
    page: number | null;
    cursor: string | null;
    perPage: number | null;
    filters: Record<string, FilterValue>;
};

/** What the user may do to a record, as the `can` props name it. */
export type RecordAbility = 'view' | 'update' | 'delete';

/** What the user may do to each record of the list page, by route key. */
export type RecordAbilities = Record<string, RecordAbility[]>;

/**
 * The URLs that a table's `record_url` gives the list page's rows, by route key: `null` for a row that isn't a link.
 * A row the table gives no URL links to its record's page.
 */
export type RecordUrls = Record<string, string | null>;

/**
 * What each record action is on each record of the list page, by route key, then by action name. A record doesn't
 * show an action that it has no state for.
 */
export type RecordActionStates = Record<string, Record<string, RecordActionState>>;

/** A relation manager's tab under a record's edit and View pages, which their `relationManagers` prop lists. */
export type RelationManagerTab = { name: string; label: string; icon?: Icon };

/**
 * A relation manager's table, the page's prop `relationManager:{name}`: the manager's schema, with the header actions
 * that the user may run, and a page of the owner's related records, with what the user may do to each.
 */
export type RelationManagerTable = {
    resource: Resource;
    /** The labels of the records that the create modal's relationship selects start with. */
    optionLabels: OptionLabels;
    records: Records;
    can: RecordAbilities;
    recordActions: RecordActionStates;
    query: TableQuery;
};

/**
 * The names of the bulk actions that each record of the list page allows, by route key. A record without any can't be
 * selected.
 */
export type BulkActionNames = Record<string, string[]>;

export type SharedData = {
    panel: Panel;
    /** The messages of the panel's locale, by key: Halogen's `en` catalog under the host's translations. */
    translations: Record<string, string>;
    auth: { user: PanelUser | null };
    /** The badges of the sidebar's items, by URL, once they load after the page: only a panel with badges has them. */
    navigationBadges?: Record<string, NavigationBadge>;
    /** How many of the user's notifications are unread, which every page of a panel that keeps them carries. */
    unreadDatabaseNotificationsCount?: number;
    /** The user's notifications, newest first, once the drawer asks for them: the pages it has scrolled through. */
    databaseNotifications?: { data: DatabaseNotification[] };
};

export type BreadcrumbItem = { title: string; href?: string };

/**
 * What a page passes to its persistent layout: its title, description and breadcrumbs, the header actions that the
 * renderer draws as its `Node`, and how wide the content is at most, when the resource or the page sets its own width.
 */
export type LayoutProps<Node = unknown> = {
    title: string;
    description?: string;
    breadcrumbs?: BreadcrumbItem[];
    actions?: Node;
    maxContentWidth?: Width | null;
};

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        flashDataType: Flash;
        sharedPageProps: SharedData;
        layoutProps: LayoutProps;
    }
}
