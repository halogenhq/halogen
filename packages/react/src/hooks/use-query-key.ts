import { readJson, userStorageKey, writeJson } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import { useIsRequesting } from '@/lib/writes';

type Options = {
    /** The key that opens when the URL names none, such as a tabs' `activeTab`, rather than the first. */
    fallback?: string | null;
    /**
     * The name under which the browser remembers the open key for the logged-in user, on every page of the panel's
     * resource that shows it, such as a tabs' `persistTab`. The URL's key opens first, then the remembered one.
     */
    remember?: string | null;
};

/**
 * Which of `keys` is open, such as a tab or a wizard step, a function that opens another, and the key whose write to
 * the URL has landed: the open one is the one that the page URL's query string parameter `name` names, or else the
 * remembered one, or else the `fallback`, or else the first. Opening one writes it to the URL, which a reload or a
 * shared link then opens, by replacing the history entry without a request or a move of the focus. The state changes at
 * once, so that a caller may `flushSync` it, and the write lands later, once the history entry is replaced.
 */
export function useQueryKey(
    name: string,
    keys: string[],
    { fallback, remember }: Options = {},
): [string, (key: string) => void, string] {
    const storageKey = useRememberedKey(remember);
    const { url } = usePage();
    const first = fallback && keys.includes(fallback) ? fallback : keys[0];
    const [open, setOpen] = useState(() => {
        const key = new URL(url ?? window.location.href, window.location.origin).searchParams.get(name);
        const stored = storageKey && readJson(storageKey, 'text');
        return [key, stored].find((candidate) => candidate != null && keys.includes(candidate)) ?? first;
    });
    // A key that is gone, such as a tab whose fields a condition now hides, falls back to the first.
    const current = keys.includes(open) ? open : first;
    const requesting = useIsRequesting();
    const written = useRef(current);
    const [landed, setLanded] = useState(current);

    useEffect(() => {
        // A partial reload already in flight would put the URL it started from back over the tab's.
        if (requesting || written.current === current) return;
        written.current = current;
        if (storageKey) writeJson(storageKey, current, 'text');
        const next = new URL(window.location.href);
        next.searchParams.set(name, current);
        router.replace({
            url: `${next.pathname}${next.search}${next.hash}`,
            preserveScroll: true,
            preserveState: true,
            preserveFlash: true,
            onFinish: () => setLanded(current),
        });
    }, [name, current, storageKey, requesting]);

    return [current, setOpen, landed];
}

/**
 * The key under which the browser remembers `name` for the logged-in user, on the pages of the panel's resource that
 * the page shows, or of the panel on another page: `null` without a name.
 */
export function useRememberedKey(name: string | null | undefined) {
    const { panel, auth, resource } = usePage<{ resource?: { slug: string } }>().props;
    if (!name) return null;
    return userStorageKey(name, { auth, panel }, `${panel?.path ?? ''}/${resource?.slug ?? ''}`);
}
