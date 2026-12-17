import { openActionLink, type ActionLink } from '@halogenhq/core/action-link';
import { useEffect, useEffectEvent } from 'react';

// Opens the action that the page's address names, once, as the page shows (see `openActionLink`).
export function useActionLink(open: (link: ActionLink) => boolean) {
    const openLinked = useEffectEvent(() => openActionLink(open));
    useEffect(() => openLinked(), []);
}
