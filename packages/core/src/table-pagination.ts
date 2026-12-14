import { plainNumber } from './format';
import { trim } from './whitespace';
import type { Translator } from './i18n';
import type { CursorPaginator, PaginatorLink, Records, ResourceRecord } from './contract.gen';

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
 * What a count that the table's `countLimit` bounds knows when it went past the limit, as the server counts one
 * record more than the limit: the limit, which reads as that many and more. `null` when the count is exact.
 */
export function cappedCount(count: number, countLimit?: number | null): number | null {
    return countLimit != null && count > countLimit ? countLimit : null;
}

/**
 * What a list knows of its total when it knows no exact one: the table's `countLimit`, which a total past it reads as
 * that many and more, or the total of the records that a search engine found more of than the list reads, when
 * `searchCapped`. `null` when the total is exact, or the paginator has none.
 */
export function cappedTotal(records: Records, countLimit?: number | null, searchCapped = false): number | null {
    if (!('total' in records)) return null;
    return cappedCount(records.total, countLimit) ?? (searchCapped ? records.total : null);
}

/** The number of records across every page, which only a numbered paginator with an exact total knows. */
export function recordsTotal(records: Records, countLimit?: number | null): number | null {
    if (!('total' in records) || cappedTotal(records, countLimit) !== null) return null;
    return records.total;
}

/** Whether the list pages by cursor, with no page numbers and no total. */
export function isCursorPaginator(records: Records): records is CursorPaginator {
    return 'next_cursor' in records;
}

/**
 * The range of records that the page shows out of how many match, as the paginator knows them, which the table also
 * announces after a visit that changes its records. A `capped` total reads as that many and more.
 */
export function paginationSummary(records: Records, t: Translator, capped: number | null = null): string {
    if (isCursorPaginator(records)) {
        const count = records.data.length;
        return count ? t('table.pagination.results', { count }) : t('table.pagination.empty');
    }
    if (capped !== null)
        return t('table.pagination.capped_range', {
            from: records.from ?? 0,
            to: records.to ?? 0,
            count: capped,
        });
    if ('total' in records)
        return records.total
            ? t('table.pagination.range', {
                  from: records.from ?? 0,
                  to: records.to ?? 0,
                  count: records.total,
              })
            : t('table.pagination.empty');
    return records.from
        ? t('table.pagination.simple_range', {
              from: records.from,
              to: records.to ?? records.from,
          })
        : t('table.pagination.empty');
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
    const page = plainNumber(trim(text));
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
