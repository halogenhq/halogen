import { HttpResponseError } from '@inertiajs/core';
import { describe, expect, it, vi } from 'vitest';
import * as Y from 'yjs';
import { CARET_AWARENESS, COLLABORATION_UPDATED } from './broadcast-events';
import {
    collaborationChannel,
    CollaborationProvider,
    fromBase64,
    SUBSCRIBED,
    toBase64,
    type CollaborationChannel,
    type CollaborationTransport,
} from './collaboration';

// Keeps the draft and relays to the others, as the sync route and the document's channel do.
class Server {
    draft: Uint8Array | null = null;
    channels: Channel[] = [];

    transport(from: () => Channel | undefined): CollaborationTransport {
        return {
            fetch: async (stateVector) => {
                if (!this.draft) return null;
                return stateVector ? Y.diffUpdate(this.draft, stateVector) : this.draft;
            },
            send: async (update, initial) => {
                if (initial) {
                    if (this.draft) return false;
                    this.draft = update;
                } else {
                    if (!this.draft) return false;
                    this.draft = Y.mergeUpdates([this.draft, update]);
                }
                for (const channel of this.channels) {
                    if (channel !== from()) channel.emit(COLLABORATION_UPDATED, { update: toBase64(update) });
                }
                return true;
            },
        };
    }
}

class Channel implements CollaborationChannel {
    subscribed = true;
    private handlers = new Map<string, Set<(data: never) => void>>();
    constructor(private readonly server: Server) {
        server.channels.push(this);
    }
    bind(event: string, callback: (data: never) => void) {
        if (!this.handlers.has(event)) this.handlers.set(event, new Set());
        this.handlers.get(event)!.add(callback);
    }
    unbind(event: string, callback: (data: never) => void) {
        this.handlers.get(event)?.delete(callback);
    }
    trigger(event: string, data: unknown) {
        for (const channel of this.server.channels) if (channel !== this) channel.emit(event, data);
        return true;
    }
    emit(event: string, data: unknown) {
        for (const callback of this.handlers.get(event) ?? []) callback(data as never);
    }
}

function browser(server: Server, saved: string) {
    const doc = new Y.Doc();
    const channel = new Channel(server);
    const provider = new CollaborationProvider(
        doc,
        server.transport(() => channel),
        {
            seed: (fragment) => fragment.insert(0, [new Y.XmlText(saved)]),
        },
    );
    provider.connect(channel);
    const text = () => doc.getXmlFragment('default').toString();
    return { doc, channel, provider, text };
}

const settled = () => new Promise((resolve) => setTimeout(resolve, 0));

describe('a collaborative document', () => {
    it('starts its draft from the saved value once, and the next browser loads the draft', async () => {
        const server = new Server();
        const ann = browser(server, 'Hello');
        await ann.provider.ready;
        const bob = browser(server, 'Hello');
        await bob.provider.ready;

        expect([ann.provider.seeded, bob.provider.seeded]).toEqual([true, false]);
        expect(bob.text()).toBe('Hello');
    });

    it("merges each browser's edits through the draft and relays them to the others", async () => {
        const server = new Server();
        const ann = browser(server, 'Hello');
        await ann.provider.ready;
        const bob = browser(server, 'Hello');
        await bob.provider.ready;

        (ann.doc.getXmlFragment('default').get(0) as Y.XmlText).insert(5, ' world');
        (bob.doc.getXmlFragment('default').get(0) as Y.XmlText).insert(0, '> ');
        await settled();
        await settled();

        expect(ann.text()).toBe('> Hello world');
        expect(bob.text()).toBe('> Hello world');
        const stored = new Y.Doc();
        Y.applyUpdate(stored, server.draft!);
        expect(stored.getXmlFragment('default').toString()).toBe('> Hello world');
    });

    it('starts the draft again from the document when a prune left it gone', async () => {
        const server = new Server();
        const ann = browser(server, 'Hello');
        await ann.provider.ready;
        server.draft = null;

        (ann.doc.getXmlFragment('default').get(0) as Y.XmlText).insert(5, '!');
        await settled();
        await settled();

        const stored = new Y.Doc();
        Y.applyUpdate(stored, server.draft!);
        expect(stored.getXmlFragment('default').toString()).toBe('Hello!');
    });

    it('fetches what it missed each time its subscription succeeds, after a reconnection too', async () => {
        const server = new Server();
        const ann = browser(server, 'Hello');
        await ann.provider.ready;
        const doc = new Y.Doc();
        const channel = new Channel(server);
        channel.subscribed = false;
        const bob = new CollaborationProvider(
            doc,
            server.transport(() => channel),
            {
                seed: () => {},
            },
        );
        bob.connect(channel);
        await bob.ready;
        const text = () => doc.getXmlFragment('default').toString();

        // Ann writes before Bob's subscription succeeds, and again while his socket is away: the channel relays
        // neither to him.
        server.channels.splice(server.channels.indexOf(channel), 1);
        (ann.doc.getXmlFragment('default').get(0) as Y.XmlText).insert(5, ' world');
        await settled();
        expect(text()).toBe('Hello');
        channel.subscribed = true;
        channel.emit(SUBSCRIBED, {});
        await settled();
        expect(text()).toBe('Hello world');

        channel.subscribed = false;
        (ann.doc.getXmlFragment('default').get(0) as Y.XmlText).insert(11, '!');
        await settled();
        expect(text()).toBe('Hello world');
        channel.subscribed = true;
        channel.emit(SUBSCRIBED, {});
        await settled();
        expect(text()).toBe('Hello world!');
    });

    it("tells the others the user's caret, and that it left", async () => {
        const server = new Server();
        const ann = browser(server, 'Hello');
        await ann.provider.ready;
        const bob = browser(server, 'Hello');
        await bob.provider.ready;

        ann.provider.awareness.setLocalStateField('user', { id: 1, name: 'Ann', avatarUrl: null });
        await new Promise((resolve) => setTimeout(resolve, 150));
        expect(bob.provider.awareness.getStates().get(ann.doc.clientID)).toEqual({
            user: { id: 1, name: 'Ann', avatarUrl: null },
        });

        ann.provider.destroy();
        expect(bob.provider.awareness.getStates().has(ann.doc.clientID)).toBe(false);
    });

    it('sends no caret once the server refused client events', async () => {
        const server = new Server();
        const ann = browser(server, 'Hello');
        await ann.provider.ready;
        const heard: unknown[] = [];
        new Channel(server).bind(CARET_AWARENESS, (data) => heard.push(data));

        ann.provider.withoutCarets();
        ann.provider.awareness.setLocalStateField('user', { id: 1, name: 'Ann', avatarUrl: null });
        await new Promise((resolve) => setTimeout(resolve, 150));

        expect(heard).toEqual([]);
    });

    it('syncs nothing for a user whom the server refuses to let join', async () => {
        const refusal = new HttpResponseError('Forbidden', { status: 403, data: '', headers: {} });
        const sent: Uint8Array[] = [];
        const doc = new Y.Doc();
        const provider = new CollaborationProvider(
            doc,
            {
                fetch: () => Promise.reject(refusal),
                send: async (update) => {
                    sent.push(update);
                    return true;
                },
            },
            { seed: (fragment) => fragment.insert(0, [new Y.XmlText('Hello')]) },
        );
        await provider.ready;

        doc.getXmlFragment('default').insert(0, [new Y.XmlText('Mine')]);
        await settled();

        expect(provider.refused).toBe(true);
        expect(sent).toEqual([]);
    });

    it('tries again after the CSRF check refused a sync, which lets everyone join', async () => {
        vi.useFakeTimers();
        const expired = new HttpResponseError('Forbidden', {
            status: 403,
            data: '',
            headers: { 'x-csrf-error': 'token-mismatch' },
        });
        let attempts = 0;
        const provider = new CollaborationProvider(
            new Y.Doc(),
            {
                fetch: () => (++attempts === 1 ? Promise.reject(expired) : Promise.resolve(null)),
                send: () => Promise.resolve(true),
            },
            { seed: (fragment) => fragment.insert(0, [new Y.XmlText('Hello')]) },
        );
        await vi.advanceTimersByTimeAsync(2_000);
        await provider.ready;
        if (vi.isFakeTimers()) vi.runOnlyPendingTimers();
        vi.useRealTimers();

        expect(provider.refused).toBe(false);
        expect(attempts).toBe(2);
    });
});

describe('the channel of a collaborative field', () => {
    it("names the record's channel and the field", () => {
        expect(collaborationChannel('halogen.admin.posts.7', 'content')).toBe(
            'halogen-collaboration.admin.posts.7.content',
        );
    });
});

describe('base64', () => {
    it('round-trips every byte', () => {
        const bytes = Uint8Array.from({ length: 256 }, (_, index) => index);
        expect(fromBase64(toBase64(bytes))).toEqual(bytes);
    });
});
