import type { SavedView } from './contract.gen';

// A view doesn't keep the list's page, nor how far a board's columns loaded.
const PAGING = /^(page|cursor|limits\[.*\])$/;

// `base` is the list's own address.
export function savedViewsUrl(base: string, id?: string): string {
    return id === undefined ? `${base}/saved-views` : `${base}/saved-views/${encodeURIComponent(id)}`;
}

export function viewUrl(base: string, query: string): string {
    return query === '' ? base : `${base}?${query}`;
}

// `url` is an address from its path on, or a query string as a view keeps it. A list's address holds its parameters in
// the order that its visit wrote them, and the arrays of its filters with indexes or without, which don't change what
// it shows.
export function viewQuery(url: string): string {
    const query = url.startsWith('/') ? new URL(url, 'http://localhost').search : url;
    const pairs = [...new URLSearchParams(query)]
        .filter(([name]) => !PAGING.test(name))
        .map(([name, value]): [string, string] => [name.replace(/\[\d+\]$/, '[]'), value]);
    return new URLSearchParams(pairs).toString();
}

export function sameViewQuery(a: string, b: string): boolean {
    const sorted = (query: string) => [...new URLSearchParams(viewQuery(query))].map(String).sort().join('&');
    return sorted(a) === sorted(b);
}

// The user's own views come first, so their own wins over a shared one alike.
export function activeView(views: SavedView[], url: string): SavedView | undefined {
    return views.find((view) => sameViewQuery(view.state.query, url));
}

export function viewGroups(views: SavedView[]): { mine: SavedView[]; shared: SavedView[] } {
    return { mine: views.filter((view) => view.isOwn), shared: views.filter((view) => !view.isOwn) };
}

// Whether the server opens the bare list with one of the user's views.
export function opensDefaultView(views: SavedView[]): boolean {
    return views.some((view) => view.isOwn && view.isDefault && view.state.query !== '');
}
