import { plainNumber } from './format';
import { trim } from './whitespace';
import type { Translator } from './i18n';
import type { CursorPaginator, PaginatorLink, Records, Resource, ResourceRecord } from './contract.gen';

// `undefined` drops a parameter. The visit carries the `total` that the list counted, which the server then doesn't
// count again.
export type PageChange = {
    page?: number;
    per_page?: number;
    cursor?: string;
    total?: number;
};

const TOTAL = 'total';

// The server counts one record more than `countLimit`, so a count past it reads as that many and more. `null` when the
// count is exact.
export function cappedCount(count: number, countLimit?: number | null): number | null {
    return countLimit != null && count > countLimit ? countLimit : null;
}

// The table's `countLimit`, or with `searchCapped`, the total of a search engine that found more records than the list
// reads. `null` when the total is exact, or the paginator has none.
export function cappedTotal(records: Records, countLimit?: number | null, searchCapped = false): number | null {
    if (!('total' in records)) return null;
    return cappedCount(records.total, countLimit) ?? (searchCapped ? records.total : null);
}

// Only a numbered paginator with an exact total knows it.
export function recordsTotal(records: Records, countLimit?: number | null): number | null {
    if (!('total' in records) || cappedTotal(records, countLimit) !== null) return null;
    return records.total;
}

export function isCursorPaginator(records: Records): records is CursorPaginator {
    return 'next_cursor' in records;
}

// Whether these are every record of the list, which a `capped` total never says.
function isOnlyPage(records: Records): boolean {
    if ('next_cursor' in records) return !records.next_cursor && !records.prev_cursor;
    return records.current_page === 1 && !('last_page' in records ? records.last_page > 1 : records.next_page_url);
}

// The table also announces it after a visit that changes its records. A list on one page says how many it has, as "4
// venues". A `capped` total reads as that many and more.
export function paginationSummary(
    records: Records,
    { modelLabel, pluralModelLabel }: Pick<Resource, 'modelLabel' | 'pluralModelLabel'>,
    t: Translator,
    capped: number | null = null,
): string {
    const count = records.data.length;
    if (count > 0 && capped === null && isOnlyPage(records))
        return t('table.records', { count, label: count === 1 ? modelLabel : pluralModelLabel });
    if (isCursorPaginator(records)) {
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

export function pageTurn(records: Records, page: number): PageChange {
    return 'total' in records ? { page, total: records.total } : { page };
}

// `null` for a page that shows already, and for the last page when the paginator doesn't count the pages or its total
// is `capped`. A list paged by cursor starts again without one.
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

// Whether every one of `sizes` shows the whole list on its one page, so that the choice of a size changes nothing.
export function fitsEveryPageSize(records: Records, sizes: number[], capped: number | null = null): boolean {
    return capped === null && isOnlyPage(records) && records.data.length <= Math.min(...sizes);
}

export function leavesPagesOut(links: PaginatorLink[]): boolean {
    return links.slice(1, -1).some((link) => !link.page);
}

// `null` when the text names none of the pages.
export function typedPage(text: string, lastPage: number): number | null {
    const page = plainNumber(trim(text));
    return Number.isInteger(page) && page >= 1 && page <= lastPage ? page : null;
}

// `rows` are the records that a search in the browser keeps, so the range and the total count those: a search that
// keeps none reads as no results rather than as the page that the server sent.
export function shownRecords(records: Records, rows: ResourceRecord[]): Records {
    if ('next_cursor' in records) return { ...records, data: rows };
    const range = { data: rows, from: rows.length ? 1 : null, to: rows.length || null };
    return 'total' in records ? { ...records, ...range, total: rows.length, last_page: 1 } : { ...records, ...range };
}

// The list counts again when it returns to a query that the browser kept.
export function withoutCarriedTotal(query: string): string {
    return query
        .split('&')
        .filter((part) => part !== '' && part.split('=')[0] !== TOTAL)
        .join('&');
}
