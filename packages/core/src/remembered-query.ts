import { readJson, removeStorage, userStorageKey, writeJson, type StorageOwner } from './user-storage';

// The query that a user last left each list and dashboard with, under the page's own address, so that its links open
// the page on it at once (D22).
type QueryPage = 'list' | 'dashboard';

const listeners = new Set<() => void>();

// An empty string for a page left without one.
export function rememberedQuery(page: QueryPage, owner: StorageOwner, url: string): string {
    return readJson(userStorageKey(page, owner, url), 'text') ?? '';
}

export function rememberQuery(page: QueryPage, owner: StorageOwner, url: string, query: string) {
    const key = userStorageKey(page, owner, url);
    if (query === '') removeStorage(key);
    else writeJson(key, query, 'text');
    for (const listener of listeners) listener();
}

// What a link to `url` opens: a list or a dashboard on the query that the user left it with. A link that names its own
// query keeps it.
export function rememberedUrl(owner: StorageOwner, url: string): string {
    if (/[?#]/.test(url)) return url;
    const { origin, pathname } = new URL(url, window.location.href);
    if (origin !== window.location.origin) return url;
    const query = rememberedQuery('list', owner, pathname) || rememberedQuery('dashboard', owner, pathname);
    return query ? `${url}?${query}` : url;
}

// Called as this tab or another one of the browser remembers or forgets a query.
export function subscribeToRememberedQueries(listener: () => void): () => void {
    listeners.add(listener);
    window.addEventListener('storage', listener);
    return () => {
        listeners.delete(listener);
        window.removeEventListener('storage', listener);
    };
}

// The query that a list visits at once in place of `current`, the one that the user arrived with: the remembered one
// after a redirect to the bare list, or none when the remembered one hid a default view, saved in another browser
// since, which the server opens a bare list with. A list that the browser loads by its address shows what the address
// says.
export function arrivalQuery(
    current: string,
    remembered: string,
    { loaded, hasDefaultView }: { loaded: boolean; hasDefaultView: boolean },
): string | undefined {
    if (loaded || remembered === '') return undefined;
    if (hasDefaultView) return current === remembered ? '' : undefined;
    return current === '' ? remembered : undefined;
}

// The part of an address's query that a dashboard's filters fill.
/** @internal */
export function filtersQuery(search: string): string {
    const params = new URLSearchParams(search);
    return new URLSearchParams([...params].filter(([name]) => name.startsWith('filters['))).toString();
}
