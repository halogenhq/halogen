import { router, type Page, type PendingVisit } from '@inertiajs/core';
import type { RecordKey, SharedProps } from './contract.gen';

let member = new AbortController();

// Aborts once the user logs out, or an impersonation starts or ends, until another user's page comes. A channel asked for
// as that user isn't the next one's.
export function memberSignal(): AbortSignal {
    return member.signal;
}

// `followSession` starts it before the app, as the user may leave before the realtime's code has loaded.
export function followMember(): (() => void)[] {
    let user: RecordKey | undefined;
    return [
        router.on('navigate', ({ detail }) => {
            user = userOf(detail.page);
        }),
        router.on('start', ({ detail: { visit } }) => {
            if (endsSession(visit)) member.abort();
        }),
        router.on('finish', ({ detail: { visit } }) => {
            if (endsSession(visit)) renew();
        }),
        router.on('location', ({ detail: { url } }) => {
            if (/\/impersonation\/[^/]+$/.test(url.pathname)) member.abort();
        }),
        // A partial reload that was in flight brings the leaving user's page once more.
        router.on('beforeUpdate', ({ detail }) => {
            if (userOf(detail.page) !== user) renew();
        }),
    ];
}

function renew() {
    if (member.signal.aborted) member = new AbortController();
}

function endsSession({ method, url }: PendingVisit): boolean {
    return (
        (method === 'post' && url.pathname.endsWith('/logout')) ||
        (method === 'delete' && url.pathname.endsWith('/impersonation'))
    );
}

function userOf(page: Page): RecordKey | undefined {
    return (page.props as Partial<SharedProps>).auth?.user?.id;
}
