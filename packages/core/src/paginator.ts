import type { ResourceRecord } from './schema.gen';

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
