// The panel's realtime (D28): Inertia's live props over its Pusher transport, which Reverb speaks. The server makes a
// list's records live on its resource's channel and the user's unread count live on their own; Inertia subscribes to
// the channels of the page shown and reloads the props that an event feeds. pusher-js loads only in a panel that
// broadcasts, once its first page has painted.
import { afterWrites, isWriting, type Broadcasting, type Notification, type SharedProps } from '@halogenhq/core';
import { configureLive, http } from '@inertiajs/core';
import { pusher } from '@inertiajs/core/pusher';
import { router } from '@inertiajs/react';
import type Pusher from 'pusher-js';
import { toast } from '@/lib/toast';

/** The event of a write of a resource's records, `halogen::broadcast::RecordsChanged`. */
export const RECORDS_CHANGED = 'RecordsChanged';

/** The event of a notification sent to the user with `Notification::broadcast`, on their own channel. */
const NOTIFICATION = 'halogen.notification';

/**
 * What a `RecordsChanged` carries: the IDs of the record and of the user who wrote it alone, which the reload reads
 * under the user's policy, and whether the write deleted the record.
 */
export type RecordsChanged = {
    panel: string;
    tenant: string | null;
    resource: string;
    key: string | number;
    actor: string | number;
    deleted: boolean;
};

let connected: Promise<Pusher> | undefined;

/** The props that events fed during a write, which reload together once it lands, but those that it reloaded. */
const held = new Set<string>();

/**
 * The route that authorizes the channels of the page shown: the panel's, or in a panel with tenants the tenant's,
 * whose channels the panel's own route refuses.
 */
let authEndpoint = '';

/**
 * Connects the page to the panel's Reverb server and hands Inertia the client as its live transport, once: a later
 * call returns the first connection, whose client a form also subscribes to its record's presence channel with. Each
 * private channel is authorized by the route of the page shown, through Inertia's client, which sends the XSRF token.
 * A visit's page names its route before Inertia subscribes to the page's channels, so a visit to another tenant asks
 * that tenant's. A notification broadcast to the user shows as a toast. An event that arrives while a write is in
 * flight reloads its props once the write lands, as every background request of the panel waits for one, since the
 * two requests would race for the write's toast (see `isWriting`): those that the page the write lands on brought back
 * already hold what the events told of, and the others reload together.
 */
export function connectRealtime(broadcasting: Broadcasting): Promise<Pusher> {
    authEndpoint = broadcasting.authEndpoint;
    connected ??= import('pusher-js').then(({ default: Pusher }) => {
        const client = new Pusher(broadcasting.key, {
            cluster: '',
            wsHost: broadcasting.wsHost,
            wsPort: broadcasting.wsPort,
            wssPort: broadcasting.wsPort,
            forceTLS: broadcasting.forceTls,
            enabledTransports: ['ws', 'wss'],
            channelAuthorization: {
                customHandler: ({ socketId, channelName }, callback) => {
                    http.getClient()
                        .request({
                            method: 'post',
                            url: authEndpoint,
                            data: JSON.stringify({ socket_id: socketId, channel_name: channelName }),
                            headers: { Accept: 'application/json', 'content-type': 'application/json' },
                        })
                        .then((response) => callback(null, JSON.parse(response.data)))
                        .catch((error: unknown) =>
                            callback(error instanceof Error ? error : new Error(String(error)), null),
                        );
                },
            },
        });
        router.on('live', ({ detail }) => {
            if (detail.event === NOTIFICATION) void toast(detail.payload as Notification);
        });
        router.on('beforeUpdate', ({ detail }) => {
            const next = (detail.page.props as Partial<SharedProps>).panel?.broadcasting?.authEndpoint;
            if (next) authEndpoint = next;
        });
        router.on('live', ({ detail }) => {
            if (!isWriting()) return;
            if (held.size === 0)
                void afterWrites().then(() => {
                    const only = [...held];
                    held.clear();
                    if (only.length > 0) router.reload({ only, preserveErrors: true });
                });
            for (const prop of detail.props) held.add(prop);
            return false;
        });
        router.on('finish', ({ detail: { visit } }) => {
            if (visit.method === 'get' || !visit.completed) return;
            for (const prop of held) if (visit.only.length === 0 || visit.only.includes(prop)) held.delete(prop);
        });
        configureLive(pusher({ client }));
        return client;
    });
    return connected;
}
