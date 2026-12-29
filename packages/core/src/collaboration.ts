// `@halogenhq/core/collaboration`: how a collaborative field's Yjs document syncs, which every renderer's editor binds
// to its own editing library. The document syncs through the panel's sync route, which merges each update into the
// stored draft and relays it on the document's channel, and the carets travel between the browsers as client events on
// that channel. A client event can't carry the document: a paste of a long article is twice Reverb's cap, which closes
// the sender's connection, and an event passes the server by, so no draft would be stored for the next browser. Only the
// editors import it, so it is an entry of its own, with Yjs, which the panel's shell leaves out.
import { HttpResponseError } from '@inertiajs/core';
import { Awareness, applyAwarenessUpdate, encodeAwarenessUpdate, removeAwarenessStates } from 'y-protocols/awareness';
import * as Y from 'yjs';
import type {
    CollaborationAccepted,
    CollaborationSync,
    CollaborationUpdate,
    CollaborationUpdated,
} from './contract.gen';
import { CARET_AWARENESS, COLLABORATION_UPDATED } from './broadcast-events';
import { isTokenMismatch, requestJson } from './writes';

// Fires again each time the socket reconnects.
/** @internal */
export const SUBSCRIBED = 'pusher:subscription_succeeded';

// The origin of what the server or the others sent, which the provider doesn't send back.
const REMOTE = Symbol('remote');

// How long a failed sync waits, and how often a caret tells the others at most.
const RETRY = 2_000;
const CARET_INTERVAL = 100;

export function collaborationUrl(recordUrl: string, name: string): string {
    return `${recordUrl}/fields/${encodeURIComponent(name)}/collaboration`;
}

// The record's presence channel is `halogen.{panel}.{resource}.{key}`.
export function collaborationChannel(presence: string, name: string): string {
    return `${presence.replace(/^halogen\./, 'halogen-collaboration.')}.${name}`;
}

// The part of pusher-js's `Channel` that the provider uses.
export type CollaborationChannel = {
    readonly subscribed: boolean;
    bind(event: string, callback: (data: never) => void): unknown;
    unbind(event: string, callback: (data: never) => void): unknown;
    trigger(event: string, data: unknown): boolean;
};

export type CollaborationTransport = {
    // What the draft holds beyond `stateVector`, or all of it; `null` before the document has a draft.
    fetch(stateVector?: Uint8Array): Promise<Uint8Array | null>;
    // `initial` marks the document's first content. Answers whether the draft took the update.
    send(update: Uint8Array, initial: boolean): Promise<boolean>;
};

// The sync route at `url` as a transport.
export function httpTransport(url: string): CollaborationTransport {
    const request = <T>(method: 'get' | 'post', data?: CollaborationUpdate, stateVector?: Uint8Array) =>
        requestJson<T>({
            method,
            url,
            params: stateVector ? { state_vector: toBase64(stateVector) } : undefined,
            data,
        });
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
    // Writes the field's saved value into the content of a document that has no draft yet.
    seed: (fragment: Y.XmlFragment) => void;
    // `default` unless set.
    field?: string;
};

// Sends one request at a time, the updates written meanwhile merged into the next. `ready` resolves once the document
// holds the draft or the saved value, or with `refused` when the server doesn't let the user join, as when a condition
// disables the field on the record's saved values; the provider then syncs nothing.
export class CollaborationProvider {
    readonly awareness: Awareness;
    readonly ready: Promise<void>;
    // The document started the draft from the field's saved value, rather than load what the draft held.
    seeded = false;
    // The user then edits the document alone, as a plain field.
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

    // Each subscription, the first and each after a reconnection, fetches what the document missed, as the channel
    // relays nothing from before, and tells the others the user's caret.
    connect(channel: CollaborationChannel): void {
        if (this.destroyed || this.channel) return;
        this.channel = channel;
        channel.bind(COLLABORATION_UPDATED, this.onRelayed);
        channel.bind(CARET_AWARENESS, this.onCaret);
        channel.bind(SUBSCRIBED, this.onSubscribed);
        if (channel.subscribed) this.onSubscribed();
    }

    // For a server that refuses client events.
    withoutCarets(): void {
        this.whispers = false;
    }

    destroy(): void {
        if (this.destroyed) return;
        removeAwarenessStates(this.awareness, [this.doc.clientID], 'destroy');
        this.destroyed = true;
        clearTimeout(this.retry);
        clearTimeout(this.caret);
        this.doc.off('update', this.onUpdate);
        this.awareness.off('update', this.onAwareness);
        this.channel?.unbind(COLLABORATION_UPDATED, this.onRelayed);
        this.channel?.unbind(CARET_AWARENESS, this.onCaret);
        this.channel?.unbind(SUBSCRIBED, this.onSubscribed);
        this.awareness.destroy();
    }

    // Another browser may have started the draft first.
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

    // A draft that refused an update merges the whole document, or starts again from it when a prune left it gone.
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

    private tellCaret(): void {
        this.carets.add(this.doc.clientID);
        this.whisper();
    }

    private whisper(): void {
        const channel = this.channel;
        const clients = [...this.carets];
        this.carets.clear();
        if (!channel?.subscribed || !this.whispers || clients.length === 0) return;
        const update = encodeAwarenessUpdate(this.awareness, clients);
        this.whispers = channel.trigger(CARET_AWARENESS, { update: toBase64(update) });
    }

    private wait(): Promise<void> {
        return new Promise((resolve) => {
            this.retry = setTimeout(resolve, RETRY);
        });
    }
}

// `403` when the user may not join the document, and `404` when it isn't one. After the CSRF check's `403` the session
// expired, and the sync tries again.
function isRefused(error: unknown): boolean {
    if (!(error instanceof HttpResponseError)) return false;
    const { status } = error.response;
    return status === 404 || (status === 403 && !isTokenMismatch(error));
}

/** @internal */
export function toBase64(bytes: Uint8Array): string {
    let binary = '';
    for (const byte of bytes) binary += String.fromCharCode(byte);
    return btoa(binary);
}

/** @internal */
export function fromBase64(text: string): Uint8Array {
    return Uint8Array.from(atob(text), (char) => char.charCodeAt(0));
}
