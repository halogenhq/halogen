// What the browser keeps for the user who is logged in, under `halogen:` in `localStorage`. Each key names the user, so
// that another user of the browser never reads it, and in a panel with tenants the current tenant too.

/** @internal */
export const SINGLE_KEYS = 'halogen:single-key-shortcuts';

// The page's shared props.
export type StorageOwner = {
    auth?: { user?: { id: number | string } | null } | null;
    panel?: { tenant?: { url: string } | null } | null;
};

type PageOwner = StorageOwner & { panel?: { path: string } | null; resource?: { slug: string } | null };

// On the page at `path`, as `halogen:list:7:/admin/posts`, or
// `halogen:list:7@https://example.com/admin/forge:/admin/posts` under the tenant of that URL. The path holds what else
// scopes the state, such as the panel.
export function userStorageKey(name: string, owner: StorageOwner, path: string) {
    return `halogen:${name}:${storageOwnerKey(owner) ?? 'guest'}:${path}`;
}

// On the page's resource, or on its panel without one.
/** @internal */
export function pageStorageKey(name: string, page: PageOwner) {
    return userStorageKey(name, page, `${page.panel?.path ?? ''}/${page.resource?.slug ?? ''}`);
}

// The user's ID, and under a tenant its URL too, as `7@https://example.com/admin/forge`. `undefined` for a guest.
export function storageOwnerKey(owner: StorageOwner): string | undefined {
    const user = owner.auth?.user?.id;
    if (user === undefined) return undefined;
    const tenant = owner.panel?.tenant?.url;
    return tenant ? `${user}@${tenant}` : String(user);
}

// Query strings, identifiers and preference flags are stored as plain text.
export function readJson(key: string, format: 'text'): string | null;
export function readJson<T>(key: string): T | null;
export function readJson(key: string, format?: 'text'): unknown {
    try {
        const value = localStorage.getItem(key);
        return value === null || format === 'text' ? value : JSON.parse(value);
    } catch {
        return null;
    }
}

export function writeJson(key: string, value: string, format: 'text'): void;
export function writeJson(key: string, value: unknown): void;
export function writeJson(key: string, value: unknown, format?: 'text') {
    try {
        const text = format === 'text' ? String(value) : JSON.stringify(value);
        if (text !== undefined) localStorage.setItem(key, text);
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

// For a logout.
export function forgetUserStorage() {
    try {
        const keys = Array.from({ length: localStorage.length }, (_, index) => localStorage.key(index));
        for (const key of keys) {
            if (key?.startsWith('halogen:') && key !== SINGLE_KEYS) removeStorage(key);
        }
    } catch {
        // Storage that can't be read holds nothing to forget.
    }
}
