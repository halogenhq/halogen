/** @module @internal */

import { router } from '@inertiajs/core';

// What a page's address asks it to open: the modal of `action` on `record`, as `?action=publish&record=12`, on
// `records`, as `?action=approve-selected&records[]=1&records[]=2`, or on none. A link to an action that requires
// versions may carry each record's, as `version=3` or `versions[1]=3`, which its run then sends.
export type ActionLink = {
    action: string;
    record: string | null;
    records: string[];
    version?: string;
    versions: Record<string, string>;
};

const VERSION = /^versions\[(.+)\]$/;

export function actionLink(url: URL): ActionLink | null {
    const params = url.searchParams;
    const action = params.get('action');
    if (!action) return null;
    return {
        action,
        record: params.get('record'),
        records: params.getAll('records[]'),
        version: params.get('version') ?? undefined,
        versions: Object.fromEntries(
            [...params].flatMap(([name, value]) => {
                const key = VERSION.exec(name)?.[1];
                return key === undefined ? [] : [[key, value]];
            }),
        ),
    };
}

// Hands the link of the page's address to `open` as the page shows, and drops it from the address once the action opens,
// so that the modal opens once. `open` tells whether the action is one of its own, which another part of the page may
// run instead.
export function openActionLink(open: (link: ActionLink) => boolean): void {
    const url = new URL(window.location.href);
    const link = actionLink(url);
    if (link && open(link)) router.replace({ url: withoutActionLink(url), preserveState: true, preserveScroll: true });
}

// The page's address without the link, so that a reload doesn't open the modal again.
export function withoutActionLink(url: URL): string {
    const names = ['action', 'record', 'records[]', 'version'];
    const left = [...url.searchParams].filter(([name]) => !names.includes(name) && !VERSION.test(name));
    const query = String(new URLSearchParams(left));
    return url.pathname + (query && `?${query}`) + url.hash;
}
