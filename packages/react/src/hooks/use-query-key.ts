import { readJson, resolveUrl, userStorageKey, writeJson } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import { useBrowserState } from '@/hooks/use-hydrated';
import { useIsVisiting } from '@/lib/writes';

type Options = {
    // Opens when the URL names none, such as a tabs' `activeTab`, rather than the first.
    fallback?: string | null;
    // The browser remembers the open key under this name for the logged-in user, on every page of the panel's resource
    // that shows it, such as a tabs' `persistTab`. The URL's key wins over it.
    remember?: string | null;
};

// The open key, a function that opens another, and the key whose write to the URL has landed. Opening one replaces the
// history entry, without a request or a move of the focus. The state changes at once, so that a caller may `flushSync`
// it, and the write lands later.
export function useQueryKey(
    name: string,
    keys: string[],
    { fallback, remember }: Options = {},
): [string, (key: string) => void, string] {
    const storageKey = useRememberedKey(remember);
    const { url } = usePage();
    const first = fallback && keys.includes(fallback) ? fallback : keys[0];
    const opens = (stored: string | null) => {
        const key = resolveUrl(url ?? '').searchParams.get(name);
        return [key, stored].find((candidate) => candidate != null && keys.includes(candidate)) ?? first;
    };
    const [open, setOpen] = useBrowserState(
        () => opens(null),
        () => opens(storageKey && readJson(storageKey, 'text')),
    );
    // A key that is gone, such as a tab whose fields a condition now hides, falls back to the first.
    const current = keys.includes(open) ? open : first;
    const visiting = useIsVisiting();
    const written = useRef(current);
    const [landed, setLanded] = useState(current);

    useEffect(() => {
        // A save in flight that lands back on the page would put the URL it started from back over the tab's. A reload
        // of the page's props leaves the URL as it is.
        if (visiting || written.current === current) return;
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
    }, [name, current, storageKey, visiting]);

    return [current, setOpen, landed];
}

// On the pages of the resource that the page shows, or of the panel on another page. `null` without a name.
export function useRememberedKey(name: string | null | undefined) {
    const { panel, auth, resource } = usePage<{ resource?: { slug: string } }>().props;
    if (!name) return null;
    return userStorageKey(name, { auth, panel }, `${panel?.path ?? ''}/${resource?.slug ?? ''}`);
}
