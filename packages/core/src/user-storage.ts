/**
 * What the browser keeps for the user who is logged in, under `halogen:` in `localStorage`: their lists' last queries,
 * their dashboards' last filters, their tables' layouts, the records they opened last and the sidebar's open groups.
 * Each key names the user, so that another user of the browser never reads it, and in a panel with tenants the current
 * tenant too, so that a user who switches tenants never gets the other tenant's last search. A logout forgets them all.
 */

/** The keys that belong to the person at the browser rather than to a user, which a logout keeps. */
const BROWSER_PREFERENCES = new Set(['halogen:single-key-shortcuts']);

/**
 * Whom a key belongs to, as the page's shared props tell: the user that `auth.user` names, and in a panel with tenants
 * the tenant that `panel.tenant` names by its URL.
 */
export type StorageOwner = {
    auth?: { user?: { id: number | string } | null } | null;
    panel?: { tenant?: { url: string } | null } | null;
};

/**
 * The key of `name` for the user and the tenant of `owner`, the page's shared props, on the page at `path`, such as a
 * list's address: `halogen:list:7:/admin/posts`, or `halogen:list:7@https://example.com/admin/forge:/admin/posts` under
 * the tenant whose URL that is. The address holds what else scopes the state, such as the panel.
 */
export function userStorageKey(name: string, owner: StorageOwner, path: string) {
    return `halogen:${name}:${storageOwnerKey(owner) ?? 'guest'}:${path}`;
}

/**
 * The part of a key that names whom it belongs to: the user's ID, as `7`, and under a tenant its URL too, as
 * `7@https://example.com/admin/forge`, or `undefined` for a guest.
 */
export function storageOwnerKey(owner: StorageOwner): string | undefined {
    const user = owner.auth?.user?.id;
    if (user === undefined) return undefined;
    const tenant = owner.panel?.tenant?.url;
    return tenant ? `${user}@${tenant}` : String(user);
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
