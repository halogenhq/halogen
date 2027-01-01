import { isPanelUrl, rememberedUrl, subscribeToRememberedQueries } from '@halogenhq/core';
import type { LinkComponentBaseProps } from '@inertiajs/core';
import { Link, type InertiaLinkProps } from '@inertiajs/react';
import { useSyncExternalStore } from 'react';
import { useAuth, usePanel } from '@/lib/panel-context';

type PanelLinkProps = Omit<InertiaLinkProps, keyof LinkComponentBaseProps | 'as'> &
    Pick<LinkComponentBaseProps, 'prefetch' | 'cacheTags'> & { href: string };

// A link to a page of the panel, which opens a list or a dashboard on the query that the user left it with, so that the
// click and the prefetch on hover ask for the right page at once. The host may name an address outside the panel, as
// for its home, which no visit can follow.
export function PanelLink({ href, prefetch, cacheTags, ...props }: PanelLinkProps) {
    const auth = useAuth();
    const panel = usePanel();
    const isInPanel = isPanelUrl(href, panel.path);
    const url = useSyncExternalStore(
        subscribeToRememberedQueries,
        () => (isInPanel ? rememberedUrl({ auth, panel }, href) : href),
        () => href,
    );
    return isInPanel ? (
        <Link {...props} href={url} prefetch={prefetch} cacheTags={cacheTags} />
    ) : (
        <a {...props} href={href} />
    );
}
