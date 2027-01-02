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
import { memberSignal } from './member-signal';
import { setSocketLost } from './socket';
import { afterWrites, isWriting, requestJson } from './writes';

export { createLiveRecord, type RecordChange } from './live-record';
export { createRecordPresence, type LiveFields, type PresenceSnapshot, type RecordPresence } from './record-presence';

export type Realtime = {
    // The client of the one connection, which the first call opens, and with which a form joins its record's channels.
    connect: (broadcasting: Broadcasting) => Promise<Pusher>;
};

// How long the open tabs take, in milliseconds, to hear that the socket is lost or back. All of them lose it at once and
// find it again within a second of each other, so each tab hears of it at a moment of its own, and no more of them ask the
// server at a time than while they poll.
const SPREAD = 15_000;

// Tells the page's polls and Inertia, through `refresh`, of the socket. Inertia reloads each live prop once it hears that
// a lost one is back, and the polls go on until then. It takes the page as new at first, so a socket that opens late is
// one that is back.
function followSocket({ connection }: Pusher, refresh: (isConnected: boolean) => void): () => void {
    let isOpen = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const tellIn = (delay: number) => {
        clearTimeout(timer);
        timer = setTimeout(() => {
            setSocketLost(!isOpen);
            if (isOpen) refresh(true);
        }, delay);
    };
    const follow = ({ previous, current }: { previous: string; current: string }) => {
        const wasOpen = isOpen;
        isOpen = current === 'connected' || (isOpen && current === 'connecting' && previous !== 'connected');
        if (isOpen === wasOpen) return;
        if (!isOpen) refresh(false);
        // A page that never had it opened at a moment of its own.
        tellIn(isOpen || previous === 'connected' ? Math.random() * SPREAD : 0);
    };
    refresh(true);
    connection.bind('state_change', follow);
    return () => {
        clearTimeout(timer);
        connection.unbind('state_change', follow);
    };
}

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
                        signal: memberSignal(),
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
        router.on('beforeUpdate', ({ detail }) => {
            const next = (detail.page.props as Partial<SharedProps>).panel?.broadcasting?.authEndpoint;
            if (next) authEndpoint = next;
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
                const { transport } = pusher({ client });
                configureLive({ ...transport, onStatusChange: (refresh) => followSocket(client, refresh) });
                return client;
            });
            return connected;
        },
    };
}
