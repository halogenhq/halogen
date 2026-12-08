// The panel's realtime (D28): Inertia's live props over its Pusher transport, which Reverb speaks. The server makes a
// list's records live on its resource's channel and the user's unread count live on their own; Inertia subscribes to
// the channels of the page shown and reloads the props that an event feeds. pusher-js loads only in a panel that
// broadcasts, once its first page has painted.
import type { Broadcasting, Notification } from '@halogenhq/core';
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
    resource: string;
    key: string | number;
    actor: string | number;
    deleted: boolean;
};

let connected: Promise<Pusher> | undefined;

/**
 * Connects the page to the panel's Reverb server and hands Inertia the client as its live transport, once: a later
 * call returns the first connection, whose client a form also subscribes to its record's presence channel with. Each private channel is authorized by the panel's own route, through Inertia's
 * client, which sends the XSRF token. A notification broadcast to the user shows as a toast.
 */
export function connectRealtime(broadcasting: Broadcasting): Promise<Pusher> {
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
                            url: broadcasting.authEndpoint,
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
        configureLive(pusher({ client }));
        return client;
    });
    return connected;
}
