// `@halogenhq/core/realtime`: the panel's realtime (D28), Inertia's live props over its Pusher transport, which Reverb
// speaks. The server makes a list's records live on its resource's channel and the user's unread count live on their
// own; Inertia subscribes to the channels of the page shown and reloads the props that an event feeds. It is an entry
// of its own, which a panel that doesn't broadcast never loads.
import { configureLive, router } from '@inertiajs/core';
import { pusher } from '@inertiajs/core/pusher';
import type Pusher from 'pusher-js';
import type { ChannelAuthorizationCallback } from 'pusher-js';
import { NOTIFICATION } from './broadcast-events';
import type { Broadcasting, Notification, SharedProps } from './contract.gen';
import { afterWrites, isWriting, requestJson } from './writes';

export { createLiveRecord, type RecordChange } from './live-record';
export { createRecordPresence, type PresenceSnapshot, type RecordPresence } from './record-presence';

export type Realtime = {
    // The client of the one connection, which the first call opens, and with which a form joins its record's channels.
    connect: (broadcasting: Broadcasting) => Promise<Pusher>;
};

// The panel's one connection, which a renderer creates once for the life of the document. `notify` shows the
// notifications that the user's own channel brings. pusher-js loads with the first `connect`.
//
// A visit's page names the route that authorizes its channels before Inertia subscribes to them, so a visit to another
// tenant asks that tenant's, as the panel's own route refuses a tenant's channels. An event that arrives while a write
// is in flight reloads its props once the write lands, as the server may read them before it, and the write's page
// would replace them.
export function createRealtime({ notify }: { notify: (notification: Notification) => void }): Realtime {
    let connected: Promise<Pusher> | undefined;
    let authEndpoint = '';
    let authorizations = new AbortController();
    // The props that events fed during a write, which reload together once it lands, but those that it reloaded.
    const held = new Set<string>();

    const open = (Client: typeof Pusher, { key, wsHost, wsPort, forceTls }: Broadcasting) =>
        new Client(key, {
            cluster: '',
            wsHost,
            wsPort,
            wssPort: wsPort,
            forceTLS: forceTls,
            enabledTransports: ['ws', 'wss'],
            channelAuthorization: {
                customHandler: ({ socketId, channelName }, callback) => {
                    requestJson<Parameters<ChannelAuthorizationCallback>[1]>({
                        method: 'post',
                        url: authEndpoint,
                        signal: authorizations.signal,
                        data: { socket_id: socketId, channel_name: channelName },
                    })
                        .then((authorization) => callback(null, authorization))
                        .catch((error: unknown) =>
                            callback(error instanceof Error ? error : new Error(String(error)), null),
                        );
                },
            },
        });

    const followRouter = () => {
        router.on('live', ({ detail }) => {
            if (detail.event === NOTIFICATION) notify(detail.payload as Notification);
        });
        // A channel authorized as the user who logs out, or whose impersonation ends, isn't the next one's.
        router.on('start', ({ detail: { visit } }) => {
            const path = visit.url.pathname;
            if (
                (visit.method === 'post' && path.endsWith('/logout')) ||
                (visit.method === 'delete' && path.endsWith('/impersonation'))
            )
                authorizations.abort();
        });
        router.on('location', ({ detail: { url } }) => {
            if (/\/impersonation\/[^/]+$/.test(url.pathname)) authorizations.abort();
        });
        router.on('beforeUpdate', ({ detail }) => {
            const next = (detail.page.props as Partial<SharedProps>).panel?.broadcasting?.authEndpoint;
            if (!next) return;
            authEndpoint = next;
            if (authorizations.signal.aborted) authorizations = new AbortController();
        });
        router.on('live', ({ detail }) => {
            if (!isWriting()) return;
            if (held.size === 0) void afterWrites().then(reloadHeld);
            for (const prop of detail.props) held.add(prop);
            return false;
        });
        router.on('finish', ({ detail: { visit } }) => {
            if (visit.method === 'get' || !visit.completed) return;
            for (const prop of held) if (visit.only.length === 0 || visit.only.includes(prop)) held.delete(prop);
        });
    };

    const reloadHeld = () => {
        const only = [...held];
        held.clear();
        if (only.length > 0) router.reload({ only, preserveErrors: true });
    };

    return {
        connect: (broadcasting) => {
            authEndpoint = broadcasting.authEndpoint;
            connected ??= import('pusher-js').then(({ default: Client }) => {
                const client = open(Client, broadcasting);
                followRouter();
                configureLive(pusher({ client }));
                return client;
            });
            return connected;
        },
    };
}
