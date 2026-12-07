import type { PaginatorLink, Records } from './paginator';

/** The query-string changes of a visit to another page of a list. `undefined` drops a parameter. */
export type PageChange = { page?: number; per_page?: number; cursor?: string };

/**
 * Where a list's links to its first and last pages lead: the first page unless it shows already, and the last page
 * when its paginator counts the pages and it isn't the page shown. A list paged by cursor starts again without one.
 */
export function extremePages(records: Records): { first: PageChange | null; last: PageChange | null } {
    if ('next_cursor' in records) return { first: records.prev_cursor ? { cursor: undefined } : null, last: null };
    const first = records.current_page > 1 ? { page: 1 } : null;
    if (!('last_page' in records)) return { first, last: null };
    return { first, last: records.current_page < records.last_page ? { page: records.last_page } : null };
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
