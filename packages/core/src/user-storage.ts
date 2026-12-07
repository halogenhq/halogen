/**
 * What the browser keeps for the user who is logged in, under `halogen:` in `localStorage`: their lists' last queries,
 * their dashboards' last filters, their tables' layouts, the records they opened last and the sidebar's open groups.
 * Each key names the user, so that
 * another user of the browser never reads it, and a logout forgets them all.
 */

/** The keys that belong to the person at the browser rather than to a user, which a logout keeps. */
const BROWSER_PREFERENCES = new Set(['halogen:single-key-shortcuts']);

/**
 * The key of `name` for `user` (their ID, as the shared `auth.user` gives it) on the page at `path`, such as a list's
 * address: `halogen:list:7:/admin/posts`. The address holds what else scopes the state, such as the panel.
 */
export function userStorageKey(name: string, user: number | string | undefined, path: string) {
    return `halogen:${name}:${user ?? 'guest'}:${path}`;
}

/** The value under `key`, which storage may not offer, as in a private window. */
export function readStorage(key: string) {
    try {
        return localStorage.getItem(key);
    } catch {
        return null;
    }
}

export function writeStorage(key: string, value: string) {
    try {
        localStorage.setItem(key, value);
    } catch {
        // The value then lasts until the page is left.
    }
}

export function removeStorage(key: string) {
    try {
        localStorage.removeItem(key);
    } catch {
        // Nothing was kept.
    }
}

/** Forgets everything the browser keeps under `halogen:` for the user, as their logout does. */
export function forgetUserStorage() {
    try {
        const keys = Array.from({ length: localStorage.length }, (_, index) => localStorage.key(index));
        for (const key of keys) {
            if (key?.startsWith('halogen:') && !BROWSER_PREFERENCES.has(key)) localStorage.removeItem(key);
        }
    } catch {
        // Storage that can't be read holds nothing to forget.
    }
}
