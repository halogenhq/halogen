import { rememberedUrl, subscribeToRememberedQueries } from '@halogenhq/core';
import { Link, type InertiaLinkProps } from '@inertiajs/react';
import { useSyncExternalStore } from 'react';
import { useAuth, usePanel } from '@/lib/panel-context';

// A link to a page of the panel, which opens a list or a dashboard on the query that the user left it with, so that the
// click and the prefetch on hover ask for the right page at once.
export function PanelLink({ href, ...props }: Omit<InertiaLinkProps, 'href'> & { href: string }) {
    const auth = useAuth();
    const panel = usePanel();
    const url = useSyncExternalStore(
        subscribeToRememberedQueries,
        () => rememberedUrl({ auth, panel }, href),
        () => href,
    );
    return <Link {...props} href={url} />;
}
