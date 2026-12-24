import { readJson, resolveUrl, userStorageKey, writeJson } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/svelte';
import { untrack } from 'svelte';
import { useBrowserState } from '@/lib/use-hydrated.svelte';
import type { Current } from '@/lib/use-snapshot.svelte';
import { useIsVisiting } from '@/lib/writes';

type Options = {
    // Opens when the URL names none, such as a tabs' `activeTab`, rather than the first.
    fallback?: string | null;
    // The browser remembers the open key under this name for the logged-in user, on every page of the panel's resource
    // that shows it, such as a tabs' `persistTab`. The URL's key wins over it.
    remember?: string | null;
};

type QueryKey = {
    // The open key.
    readonly open: string;
    // Opens another, which replaces the history entry, without a request or a move of the focus. The state changes at
    // once, and the write lands later.
    setOpen: (key: string) => void;
    // The key whose write to the URL has landed.
    readonly landed: string;
};

export function useQueryKey(name: string, keys: () => string[], { fallback, remember }: Options = {}): QueryKey {
    const storageKey = useRememberedKey(remember);
    const page = usePage();
    const first = () => {
        const all = keys();
        return fallback && all.includes(fallback) ? fallback : all[0];
    };
    const opens = (stored: string | null) => {
        const key = resolveUrl(page.url ?? '').searchParams.get(name);
        const all = keys();
        return [key, stored].find((candidate) => candidate != null && all.includes(candidate)) ?? first();
    };
    const chosen = useBrowserState(
        () => opens(null),
        () => opens(storageKey.current && readJson(storageKey.current, 'text')),
    );
    // A key that is gone, such as a tab whose fields a condition now hides, falls back to the first.
    const open = $derived(keys().includes(chosen.current) ? chosen.current : first());
    const visiting = useIsVisiting();
    let written = untrack(() => open);
    let landed = $state(untrack(() => open));

    $effect(() => {
        const current = open;
        // A save in flight that lands back on the page would put the URL it started from back over the tab's. A reload
        // of the page's props leaves the URL as it is.
        if (visiting.current || written === current) return;
        written = current;
        untrack(() => {
            if (storageKey.current) writeJson(storageKey.current, current, 'text');
            const next = new URL(window.location.href);
            next.searchParams.set(name, current);
            router.replace({
                url: `${next.pathname}${next.search}${next.hash}`,
                preserveScroll: true,
                preserveState: true,
                preserveFlash: true,
                onFinish: () => (landed = current),
            });
        });
    });

    return {
        get open() {
            return open;
        },
        setOpen: (key) => (chosen.current = key),
        get landed() {
            return landed;
        },
    };
}

// On the pages of the resource that the page shows, or of the panel on another page. `null` without a name.
export function useRememberedKey(name: string | null | undefined): Current<string | null> {
    const page = usePage<{ resource?: { slug: string } }>();
    const key = $derived.by(() => {
        if (!name) return null;
        const { panel, auth, resource } = page.props;
        return userStorageKey(name, { auth, panel }, `${panel?.path ?? ''}/${resource?.slug ?? ''}`);
    });
    return {
        get current() {
            return key;
        },
    };
}
