import type { ReactNode } from 'react';
import type { Panel, PanelUser } from './schema.gen';

export * from './components';
export * from './schema.gen';

export type ResourceRecord = Record<string, unknown>;

/**
 * The props of a field in `components/fields`: its built-in's props, the value it starts with (the record's,
 * or the field's `default` on the create page) and the field's error.
 */
export type FieldProps<C> = {
    component: C;
    value: unknown;
    error?: string;
};

export type Paginator<T> = {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    from: number | null;
    to: number | null;
};

/** The JSON of Laravel for Rust's `CursorPaginator`, which a table with `cursor_paginate()` sends. */
export type CursorPaginator<T> = {
    data: T[];
    per_page: number;
    next_cursor: string | null;
    prev_cursor: string | null;
};

/** A table's page of records: numbered with a total, or by cursor. */
export type Records = Paginator<ResourceRecord> | CursorPaginator<ResourceRecord>;

export type TableQuery = {
    search: string | null;
    sort: string | null;
    descending: boolean;
    page: number | null;
    perPage: number | null;
    filters: Record<string, string>;
};

/** What the user may do to a record, as the `can` props name it. */
export type RecordAbility = 'update' | 'delete';

/** What the user may do to each record of the list page, by route key. */
export type RecordAbilities = Record<string, RecordAbility[]>;

export type SharedData = {
    panel: Panel;
    auth: { user: PanelUser | null };
};

export type FlashToast = { type: 'success' | 'error'; message: string };

export type BreadcrumbItem = { title: string; href?: string };

/** What a page passes to its persistent layout through its `layout` property. */
export type LayoutProps = {
    title: string;
    description?: string;
    breadcrumbs?: BreadcrumbItem[];
    actions?: ReactNode;
};
