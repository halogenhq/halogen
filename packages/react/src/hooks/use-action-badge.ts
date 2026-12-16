import { resolveUrl, type Action, type NavigationBadge } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { useState } from 'react';

// The badge that the server reads for an action with `countBadge`: `undefined` until it has loaded, and `null` for none.
// It loads after the page and after each whole visit, so the last one shows until the next comes.
export function useActionBadge({ name, badge }: Action): NavigationBadge | null | undefined {
    const { url, props } = usePage();
    const path = resolveUrl(url).pathname;
    const loaded = props.actionBadges as Record<string, NavigationBadge> | undefined;
    const [last, setLast] = useState({ path, loaded });
    if (loaded && loaded !== last.loaded) setLast({ path, loaded });
    const badges = loaded ?? (last.path === path ? last.loaded : undefined);
    return badges ? (badges[name] ?? badge ?? null) : badge;
}
