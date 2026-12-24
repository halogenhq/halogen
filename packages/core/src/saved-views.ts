import { router } from '@inertiajs/core';
import type { Column, SavedView, SavedViewWrite, TableLayout } from './contract.gen';
import { sameLayout } from './table-layout';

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

// The view that the list is in, and whether the list still shows it as it was saved. `chosen` is the last one that the
// list showed so, which the user stays in while they change the list, until they leave it for the bare list.
export function shownView(
    views: SavedView[],
    list: { url: string; layout: TableLayout; columns: Pick<Column, 'name'>[] },
    chosen: string | undefined,
): { view: SavedView; isEdited: boolean } | undefined {
    const alike = views.filter((view) => sameViewQuery(view.state.query, list.url));
    const isExact = ({ state }: SavedView) => !state.layout || sameLayout(state.layout, list.layout, list.columns);
    const last = views.find((view) => view.id === chosen);
    const exact = last && alike.includes(last) && isExact(last) ? last : alike.find(isExact);
    if (exact) return { view: exact, isEdited: false };
    const isBare = viewQuery(list.url) === '';
    const edited = last && (!isBare || last.state.query === '') ? last : isBare ? undefined : alike[0];
    return edited && { view: edited, isEdited: true };
}

export function viewGroups(views: SavedView[]): { mine: SavedView[]; shared: SavedView[] } {
    return { mine: views.filter((view) => view.isOwn), shared: views.filter((view) => !view.isOwn) };
}

// Whether the server opens the bare list with one of the user's views.
export function opensDefaultView(views: SavedView[]): boolean {
    return views.some((view) => view.isOwn && view.isDefault && view.state.query !== '');
}

export type SavedViewNaming =
    | { kind: 'save' }
    | { kind: 'copy'; view: SavedView }
    | { kind: 'rename'; view: SavedView };

export type SavedViewErrors = Record<string, string> | undefined;

// A partial reload also keeps the server from opening the list with the user's default view.
export function writeSavedView(method: 'post' | 'patch' | 'delete', url: string, data: SavedViewWrite) {
    return new Promise<SavedViewErrors>((resolve) => {
        let failed: SavedViewErrors;
        router.visit(url, {
            method,
            data: { ...data, layout: data.layout && { ...data.layout } },
            only: ['savedViews'],
            preserveState: true,
            preserveScroll: true,
            onError: (errors) => {
                failed = errors;
            },
            onFinish: () => resolve(failed),
        });
    });
}
