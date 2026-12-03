import { router, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

/**
 * Which of `keys` is open, such as a tab or a wizard step, and a function that opens another: the one that the page
 * URL's query string parameter `name` names, or else the first. Opening one writes it to the URL, which a reload or a
 * shared link then opens, by replacing the history entry without a request or a move of the focus. The state changes
 * at once, so that a caller may `flushSync` it.
 */
export function useQueryKey(name: string, keys: string[]): [string, (key: string) => void] {
    const { url } = usePage();
    const [open, setOpen] = useState(() => {
        const key = new URL(url ?? window.location.href, window.location.origin).searchParams.get(name);
        return key !== null && keys.includes(key) ? key : keys[0];
    });
    // A key that is gone, such as a tab whose fields a condition now hides, falls back to the first.
    const current = keys.includes(open) ? open : keys[0];
    const written = useRef(current);

    useEffect(() => {
        if (written.current === current) return;
        written.current = current;
        const next = new URL(window.location.href);
        next.searchParams.set(name, current);
        router.replace({
            url: `${next.pathname}${next.search}${next.hash}`,
            preserveScroll: true,
            preserveState: true,
            preserveFlash: true,
        });
    }, [name, current]);

    return [current, setOpen];
}
