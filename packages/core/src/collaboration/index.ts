// `@halogenhq/core/collaboration`: how a collaborative field's Yjs document syncs, which every renderer's editor binds
// to its own editing library. The document syncs through the panel's sync route, which merges each update into the
// stored draft and relays it on the document's channel, and the carets travel between the browsers as client events on
// that channel (`roadmap/research/collaborative-text-transport-2026-12-08.md`). Only the editors import it, so it is an
// entry of its own, with Yjs, which the panel's shell leaves out.
import { http, HttpResponseError } from '@inertiajs/core';
import { Awareness, applyAwarenessUpdate, encodeAwarenessUpdate, removeAwarenessStates } from 'y-protocols/awareness';
import * as Y from 'yjs';
import type {
    CollaborationAccepted,
    CollaborationSync,
    CollaborationUpdate,
    CollaborationUpdated,
} from '../schema.gen';
import { afterWrites } from '../writes';

/** The message that relays an update on the document's channel, `halogen::collaboration::sync::UPDATED`. */
export const UPDATED = 'halogen.collaboration';

/** The client event of a caret, an update of Yjs's awareness protocol. */
export const AWARENESS = 'client-awareness';

/** The event of each successful subscription to the channel: the first, and each again after the socket reconnects. */
export const SUBSCRIBED = 'pusher:subscription_succeeded';

/** The origin of what the provider applies from the server or the others, which it doesn't send back. */
const REMOTE = Symbol('remote');

/** How long a failed sync waits before it tries again, and how often a caret tells the others at most. */
const RETRY = 2_000;
const CARET_INTERVAL = 100;

/** The URL of a collaborative field's sync route: `{record}/fields/{name}/collaboration`, under the record's URL. */
export function collaborationUrl(recordUrl: string, name: string): string {
    return `${recordUrl}/fields/${encodeURIComponent(name)}/collaboration`;
}

/**
 * The private channel of the field `name`'s document, from its record's presence channel,
 * `halogen.{panel}.{resource}.{key}`: `halogen-collaboration.{panel}.{resource}.{key}.{name}`.
 */
export function collaborationChannel(presence: string, name: string): string {
    return `${presence.replace(/^halogen\./, 'halogen-collaboration.')}.${name}`;
}

/** The part of a subscribed channel that the provider uses, as pusher-js's `Channel` has it. */
export type CollaborationChannel = {
    readonly subscribed: boolean;
    bind(event: string, callback: (data: never) => void): unknown;
    unbind(event: string, callback: (data: never) => void): unknown;
    trigger(event: string, data: unknown): boolean;
};

/** How the provider reads and writes the stored draft. */
export type CollaborationTransport = {
    /** What the draft holds beyond `stateVector`, or all of it; `null` before the document has a draft. */
    fetch(stateVector?: Uint8Array): Promise<Uint8Array | null>;
    /** Sends `update`, the document's first content when `initial`; whether the draft took it. */
    send(update: Uint8Array, initial: boolean): Promise<boolean>;
};

/** The sync route at `url` as a transport, through Inertia's client, which sends the XSRF token and the socket's ID. */
export function httpTransport(url: string): CollaborationTransport {
    const request = async <T>(method: 'get' | 'post', data?: CollaborationUpdate, stateVector?: Uint8Array) => {
        // A background request, which waits for a save in flight rather than race it for the session.
        await afterWrites();
        const response = await http.getClient().request({
            method,
            url,
            params: stateVector ? { state_vector: toBase64(stateVector) } : undefined,
            data: data === undefined ? undefined : JSON.stringify(data),
            headers: {
                Accept: 'application/json',
                ...(data === undefined ? {} : { 'content-type': 'application/json' }),
            },
        });
        return JSON.parse(response.data) as T;
    };
    return {
        fetch: async (stateVector) => {
            const { update } = await request<CollaborationSync>('get', undefined, stateVector);
            return update === null ? null : fromBase64(update);
        },
        send: async (update, initial) => {
            const { accepted } = await request<CollaborationAccepted>('post', { update: toBase64(update), initial });
            return accepted;
        },
    };
}

export type ProviderOptions = {
    /** Writes the field's saved value into `fragment`, the content of a document that has no draft yet. */
    seed: (fragment: Y.XmlFragment) => void;
    /** The fragment of the document that the editor binds, `default` unless set. */
    field?: string;
};

/**
 * Syncs `doc`, a collaborative field's document, with its stored draft and the others' browsers. It loads the draft,
 * or starts it from the field's saved value, and `ready` resolves once the document holds one or the other. It then
 * sends each local update, at most one request at a time, the updates written meanwhile merged into the next; applies
 * the updates that the channel relays, fetching those too big to relay; and syncs again when the draft didn't take an
 * update, as when a prune left it gone. `awareness` holds the carets, which the document's channel carries once
 * `connect` hands it over. When the server refuses to let the user join the document, as when a condition disables the
 * field on the record's saved values, `ready` resolves with `refused`, and the provider syncs nothing.
 */
export class CollaborationProvider {
    readonly awareness: Awareness;
    readonly ready: Promise<void>;
    /** Whether the document started the draft from the field's saved value, rather than load what the draft held. */
    seeded = false;
    /** Whether the server refused to let the user join the document, which they then edit alone, as a plain field. */
    refused = false;
    private readonly field: string;
    private channel?: CollaborationChannel;
    private pending: Uint8Array[] = [];
    private sending = false;
    private synced = false;
    private destroyed = false;
    private retry?: ReturnType<typeof setTimeout>;
    private caret?: ReturnType<typeof setTimeout>;
    private carets = new Set<number>();
    private whispers = true;

    constructor(
        readonly doc: Y.Doc,
        private readonly transport: CollaborationTransport,
        private readonly options: ProviderOptions,
    ) {
        this.field = options.field ?? 'default';
        this.awareness = new Awareness(doc);
        doc.on('update', this.onUpdate);
        this.awareness.on('update', this.onAwareness);
        this.ready = this.sync();
    }

    /**
     * Listens on `channel`, the document's, which relays the others' updates and carries the carets. Each time the
     * subscription succeeds, the first time and after each reconnection, it fetches what the document missed while it
     * wasn't listening, as the channel relays nothing from before, and tells the others the user's caret.
     */
    connect(channel: CollaborationChannel): void {
        if (this.destroyed || this.channel) return;
        this.channel = channel;
        channel.bind(UPDATED, this.onRelayed);
        channel.bind(AWARENESS, this.onCaret);
        channel.bind(SUBSCRIBED, this.onSubscribed);
        if (channel.subscribed) this.onSubscribed();
    }

    /** Stops sending the carets, which the server refused as client events. */
    withoutCarets(): void {
        this.whispers = false;
    }

    /** Leaves the document: tells the others that the caret is gone, and stops syncing. */
    destroy(): void {
        if (this.destroyed) return;
        removeAwarenessStates(this.awareness, [this.doc.clientID], 'destroy');
        this.destroyed = true;
        clearTimeout(this.retry);
        clearTimeout(this.caret);
        this.doc.off('update', this.onUpdate);
        this.awareness.off('update', this.onAwareness);
        this.channel?.unbind(UPDATED, this.onRelayed);
        this.channel?.unbind(AWARENESS, this.onCaret);
        this.channel?.unbind(SUBSCRIBED, this.onSubscribed);
        this.awareness.destroy();
    }

    /**
     * Loads the draft into the document, or starts the draft from the saved value, which another browser may have
     * started first, then sends what the user wrote meanwhile.
     */
    private async sync(): Promise<void> {
        while (!this.destroyed) {
            try {
                const stored = await this.transport.fetch();
                if (this.destroyed) return;
                if (stored) {
                    Y.applyUpdate(this.doc, stored, REMOTE);
                } else {
                    const seeded = new Y.Doc();
                    this.options.seed(seeded.getXmlFragment(this.field));
                    const update = Y.encodeStateAsUpdate(seeded);
                    if (!(await this.transport.send(update, true)) || this.destroyed) continue;
                    Y.applyUpdate(this.doc, update, REMOTE);
                    this.seeded = true;
                }
                this.synced = true;
                // What the channel relayed while the draft loaded.
                if (this.channel) void this.onRelayed({ update: null });
                this.tellCaret();
                void this.flush();
                return;
            } catch (error) {
                if (isRefused(error)) {
                    this.refused = true;
                    this.destroy();
                    return;
                }
                await this.wait();
            }
        }
    }

    private onUpdate = (update: Uint8Array, origin: unknown) => {
        if (origin === REMOTE) return;
        this.pending.push(update);
        void this.flush();
    };

    /** Sends the pending updates, merged, one request at a time. */
    private async flush(): Promise<void> {
        if (!this.synced || this.sending || this.destroyed || this.pending.length === 0) return;
        this.sending = true;
        const update = Y.mergeUpdates(this.pending);
        this.pending = [];
        try {
            if (!(await this.transport.send(update, false))) await this.resync();
        } catch {
            this.pending.unshift(update);
            await this.wait();
        } finally {
            this.sending = false;
        }
        void this.flush();
    }

    /**
     * Syncs again after the draft refused an update: takes what the draft holds, and sends the whole document, which
     * the draft merges, or which starts it again when a prune left it gone.
     */
    private async resync(): Promise<void> {
        const stored = await this.transport.fetch();
        if (stored) Y.applyUpdate(this.doc, stored, REMOTE);
        await this.transport.send(Y.encodeStateAsUpdate(this.doc), !stored);
    }

    private onRelayed = async ({ update }: CollaborationUpdated) => {
        if (!this.synced || this.destroyed) return;
        try {
            const missing =
                update === null ? await this.transport.fetch(Y.encodeStateVector(this.doc)) : fromBase64(update);
            if (missing) Y.applyUpdate(this.doc, missing, REMOTE);
        } catch {
            // The next relayed update, or the next sync, brings it.
        }
    };

    private onSubscribed = () => {
        void this.onRelayed({ update: null });
        this.tellCaret();
    };

    private onCaret = ({ update }: { update: string }) => {
        const bytes = fromBase64(update);
        const known = new Set(this.awareness.getStates().keys());
        applyAwarenessUpdate(this.awareness, bytes, REMOTE);
        // A browser that joins hears of the carets already there when each tells its own again.
        const joined = [...this.awareness.getStates().keys()].some((client) => !known.has(client));
        if (joined) this.tellCaret();
    };

    private onAwareness = (
        { added, updated, removed }: { added: number[]; updated: number[]; removed: number[] },
        origin: unknown,
    ) => {
        if (origin === REMOTE) return;
        for (const client of [...added, ...updated, ...removed]) this.carets.add(client);
        if (origin === 'destroy') {
            this.whisper();
            return;
        }
        this.caret ??= setTimeout(() => {
            this.caret = undefined;
            this.whisper();
        }, CARET_INTERVAL);
    };

    /** Tells the others the user's caret again. */
    private tellCaret(): void {
        this.carets.add(this.doc.clientID);
        this.whisper();
    }

    /** Sends the carets that changed to the others; where the server refuses client events, they stay unsent. */
    private whisper(): void {
        const channel = this.channel;
        const clients = [...this.carets];
        this.carets.clear();
        if (!channel?.subscribed || !this.whispers || clients.length === 0) return;
        const update = encodeAwarenessUpdate(this.awareness, clients);
        this.whispers = channel.trigger(AWARENESS, { update: toBase64(update) });
    }

    private wait(): Promise<void> {
        return new Promise((resolve) => {
            this.retry = setTimeout(resolve, RETRY);
        });
    }
}

/**
 * Whether `error` is the sync route's refusal: the user may not join the document (`403`), or it isn't one (`404`).
 * The CSRF check's `403`, which its `X-CSRF-Error: token-mismatch` header tells apart, refuses nobody: the session
 * expired, and the sync tries again.
 */
function isRefused(error: unknown): boolean {
    if (!(error instanceof HttpResponseError)) return false;
    const { status, headers } = error.response;
    return status === 404 || (status === 403 && headers['x-csrf-error'] !== 'token-mismatch');
}

/** `bytes` as base64, as the sync route and the channel carry Yjs's updates. */
export function toBase64(bytes: Uint8Array): string {
    let binary = '';
    for (const byte of bytes) binary += String.fromCharCode(byte);
    return btoa(binary);
}

export function fromBase64(text: string): Uint8Array {
    return Uint8Array.from(atob(text), (char) => char.charCodeAt(0));
}
