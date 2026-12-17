import { actionLink, withoutActionLink, type ActionLink } from '@halogenhq/core/action-link';
import { router } from '@inertiajs/react';
import { useEffect, useEffectEvent } from 'react';

// Opens the action that the page's address names as the page shows, and drops the link from the address, so that the
// modal opens once. `open` tells whether the action is one of its own, which another part of the page may run instead.
export function useActionLink(open: (link: ActionLink) => boolean) {
    const openLinked = useEffectEvent(() => {
        const url = new URL(window.location.href);
        const link = actionLink(url);
        if (link && open(link))
            router.replace({ url: withoutActionLink(url), preserveState: true, preserveScroll: true });
    });
    useEffect(() => openLinked(), []);
}
