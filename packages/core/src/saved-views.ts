import type { SavedView, TableLayout } from './contract.gen';

/** The query parameters that page through a list, which a view doesn't keep. */
const PAGING = new Set(['page', 'cursor']);

/** What the Views menu sends to save the list's state as a view, or into one. */
export type SavedViewBody = {
    name?: string;
    /** The list's query string, without its `?`. */
    query?: string;
    layout?: TableLayout | null;
    shared?: boolean;
    isDefault?: boolean;
};

/** The address of a list's saved views, under `base`, the list's own: of one view with its `id`. */
export function savedViewsUrl(base: string, id?: string): string {
    return id === undefined ? `${base}/saved-views` : `${base}/saved-views/${encodeURIComponent(id)}`;
}

/** The list at `base` with the query string `query`. */
export function viewUrl(base: string, query: string): string {
    return query === '' ? base : `${base}?${query}`;
}

/**
 * The list's query string of `url`, an address from its path on, as the page has it, or a query string, as a view
 * keeps it: without the page. A list's address holds its parameters in the order that its visit wrote them, and the
 * arrays of its filters with indexes or without, which don't change what it shows.
 */
export function viewQuery(url: string): string {
    const query = url.startsWith('/') ? new URL(url, 'http://localhost').search : url;
    const pairs = [...new URLSearchParams(query)]
        .filter(([name]) => !PAGING.has(name))
        .map(([name, value]): [string, string] => [name.replace(/\[\d+\]$/, '[]'), value]);
    return new URLSearchParams(pairs).toString();
}

/** Whether the queries `a` and `b` show the list alike, whatever the order of their parameters. */
export function sameViewQuery(a: string, b: string): boolean {
    const sorted = (query: string) => [...new URLSearchParams(viewQuery(query))].map(String).sort().join('&');
    return sorted(a) === sorted(b);
}

/**
 * The view that the list at `url` shows: the first of `views` whose query is the list's. The user's own views come
 * first, so their own wins over a shared one alike.
 */
export function activeView(views: SavedView[], url: string): SavedView | undefined {
    return views.find((view) => sameViewQuery(view.state.query, url));
}

/** `views` as the menu lists them: the user's own, and then those that the team shares with them. */
export function viewGroups(views: SavedView[]): { mine: SavedView[]; shared: SavedView[] } {
    return { mine: views.filter((view) => view.isOwn), shared: views.filter((view) => !view.isOwn) };
}
