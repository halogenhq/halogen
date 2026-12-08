import type { PaginatorLink, Records } from './paginator';
import type { ResourceRecord } from './schema.gen';

/**
 * The query-string changes of a visit to another page of a list. `undefined` drops a parameter. A visit to another
 * page carries the `total` that the list counted, which the server then doesn't count again.
 */
export type PageChange = {
    page?: number;
    per_page?: number;
    cursor?: string;
    total?: number;
};

/** The query-string parameter of the total that a visit to another page carries. */
const TOTAL = 'total';

/**
 * What a list knows of its total when it knows no exact one: the table's `countLimit`, which a total past it reads as
 * that many and more, or the total of the records that a search engine found more of than the list reads, when
 * `searchCapped`. `null` when the total is exact, or the paginator has none.
 */
export function cappedTotal(records: Records, countLimit?: number | null, searchCapped = false): number | null {
    if (!('total' in records)) return null;
    if (countLimit != null && records.total > countLimit) return countLimit;
    return searchCapped ? records.total : null;
}

/** The number of records across every page, which only a numbered paginator with an exact total knows. */
export function recordsTotal(records: Records, countLimit?: number | null): number | null {
    if (!('total' in records) || cappedTotal(records, countLimit) !== null) return null;
    return records.total;
}

/** The visit to page `page` of a numbered list, which carries the total that the list counted. */
export function pageTurn(records: Records, page: number): PageChange {
    return 'total' in records ? { page, total: records.total } : { page };
}

/**
 * Where a list's links to its first and last pages lead: the first page unless it shows already, and the last page
 * when its paginator counts the pages, its total isn't `capped`, and it isn't the page shown. A list paged by cursor
 * starts again without one.
 */
export function extremePages(records: Records, capped = false): { first: PageChange | null; last: PageChange | null } {
    if ('next_cursor' in records)
        return {
            first: records.prev_cursor ? { cursor: undefined } : null,
            last: null,
        };
    const first = records.current_page > 1 ? pageTurn(records, 1) : null;
    if (!('last_page' in records) || capped) return { first, last: null };
    return {
        first,
        last: records.current_page < records.last_page ? pageTurn(records, records.last_page) : null,
    };
}

/** Whether a numbered paginator's `links` leave pages out between those they name. */
export function leavesPagesOut(links: PaginatorLink[]): boolean {
    return links.slice(1, -1).some((link) => !link.page);
}

/** The page that `text`, typed into the pager, names among the `lastPage` pages, or null for none of them. */
export function typedPage(text: string, lastPage: number): number | null {
    const page = Number(text.trim());
    return Number.isInteger(page) && page >= 1 && page <= lastPage ? page : null;
}

/**
 * The page of a client-side table as it shows `rows`, the records that its search in the browser keeps of the page's,
 * which holds every record of the list: its range and total count those rows, so that a search that keeps none reads
 * as no results rather than as the page the server sent.
 */
export function shownRecords(records: Records, rows: ResourceRecord[]): Records {
    if ('next_cursor' in records) return { ...records, data: rows };
    const range = { data: rows, from: rows.length ? 1 : null, to: rows.length || null };
    return 'total' in records ? { ...records, ...range, total: rows.length, last_page: 1 } : { ...records, ...range };
}

/**
 * A list's query string without the total that a visit to another page carried, which the browser keeps no copy of:
 * the list counts again when it returns to the query.
 */
export function withoutCarriedTotal(query: string): string {
    return query
        .split('&')
        .filter((part) => part !== '' && part.split('=')[0] !== TOTAL)
        .join('&');
}
