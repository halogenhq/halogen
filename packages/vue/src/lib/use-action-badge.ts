import { resolveUrl, type Action, type NavigationBadge } from '@halogenhq/core';
import { usePage } from '@inertiajs/vue3';
import { computed, toValue, type ComputedRef, type MaybeRefOrGetter } from 'vue';

// The badge that the server reads for an action with `countBadge`: `undefined` until it has loaded, and `null` for none.
// It loads after the page and after each whole visit, so the last one shows until the next comes.
export function useActionBadge(action: MaybeRefOrGetter<Action>): ComputedRef<NavigationBadge | null | undefined> {
    const page = usePage();
    let last: { path: string; loaded?: Record<string, NavigationBadge> } | undefined;
    return computed(() => {
        const { name, badge } = toValue(action);
        const path = resolveUrl(page.url).pathname;
        const loaded = page.props.actionBadges as Record<string, NavigationBadge> | undefined;
        if (loaded && loaded !== last?.loaded) last = { path, loaded };
        const badges = loaded ?? (last?.path === path ? last.loaded : undefined);
        return badges ? (badges[name] ?? badge ?? null) : badge;
    });
}
