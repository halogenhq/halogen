import { readJson, resolveUrl, userStorageKey, writeJson } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/vue3';
import { computed, ref, toValue, watch, type ComputedRef, type MaybeRefOrGetter, type Ref } from 'vue';
import { useBrowserState } from '@/lib/use-hydrated';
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
    open: ComputedRef<string>;
    // Opens another, which replaces the history entry, without a request or a move of the focus. The state changes at
    // once, and the write lands later.
    setOpen: (key: string) => void;
    // The key whose write to the URL has landed.
    landed: Readonly<Ref<string>>;
};

export function useQueryKey(
    name: string,
    keys: MaybeRefOrGetter<string[]>,
    { fallback, remember }: Options = {},
): QueryKey {
    const storageKey = useRememberedKey(remember);
    const page = usePage();
    const first = () => {
        const all = toValue(keys);
        return fallback && all.includes(fallback) ? fallback : all[0];
    };
    const opens = (stored: string | null) => {
        const key = resolveUrl(page.url ?? '').searchParams.get(name);
        const all = toValue(keys);
        return [key, stored].find((candidate) => candidate != null && all.includes(candidate)) ?? first();
    };
    const chosen = useBrowserState(
        () => opens(null),
        () => opens(storageKey.value && readJson(storageKey.value, 'text')),
    );
    // A key that is gone, such as a tab whose fields a condition now hides, falls back to the first.
    const open = computed(() => (toValue(keys).includes(chosen.value) ? chosen.value : first()));
    const visiting = useIsVisiting();
    let written = open.value;
    const landed = ref(open.value);

    watch(
        [open, visiting],
        ([current, isVisiting]) => {
            // A save in flight that lands back on the page would put the URL it started from back over the tab's. A
            // reload of the page's props leaves the URL as it is.
            if (isVisiting || written === current) return;
            written = current;
            if (storageKey.value) writeJson(storageKey.value, current, 'text');
            const next = new URL(window.location.href);
            next.searchParams.set(name, current);
            router.replace({
                url: `${next.pathname}${next.search}${next.hash}`,
                preserveScroll: true,
                preserveState: true,
                preserveFlash: true,
                onFinish: () => (landed.value = current),
            });
        },
        { flush: 'post' },
    );

    return { open, setOpen: (key) => (chosen.value = key), landed };
}

// On the pages of the resource that the page shows, or of the panel on another page. `null` without a name.
export function useRememberedKey(name: string | null | undefined): ComputedRef<string | null> {
    const page = usePage<{ resource?: { slug: string } }>();
    return computed(() => {
        if (!name) return null;
        const { panel, auth, resource } = page.props;
        return userStorageKey(name, { auth, panel }, `${panel?.path ?? ''}/${resource?.slug ?? ''}`);
    });
}
