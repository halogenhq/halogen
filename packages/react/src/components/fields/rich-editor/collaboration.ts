// A collaborative rich editor's document: the Yjs document that TipTap's Collaboration binds, synced by core's provider
// with the record's draft, and the carets that TipTap's CollaborationCaret draws. Only a collaborative editor loads it,
// with Yjs, through `useCollaboration`.
import type { PanelUser } from '@halogenhq/core';
import {
    collaborationChannel,
    collaborationUrl,
    CollaborationProvider,
    httpTransport,
    type CollaborationChannel,
} from '@halogenhq/core/collaboration';
import { generateJSON, getSchema, type AnyExtension } from '@tiptap/core';
import { Collaboration } from '@tiptap/extension-collaboration';
import { CollaborationCaret } from '@tiptap/extension-collaboration-caret';
import { prosemirrorJSONToYXmlFragment } from '@tiptap/y-tiptap';
import * as Y from 'yjs';
import { connectRealtime } from '@/lib/realtime';
import type { Collaborating, CollaborationTarget } from './use-collaboration';

/** The server's code of a client event it refuses, as where the app doesn't accept client messages. */
const CLIENT_EVENT_REFUSED = 4301;

/** The colours a caret takes, by its user, from the design tokens. */
const CARET_COLORS = ['--chart-1', '--chart-2', '--chart-3', '--chart-4'];

/**
 * Starts syncing `target`'s document: it loads the record's draft, or starts it from the saved value that the editor's
 * `extensions` read, and once it holds one, listens on the document's channel. `update` takes the extensions that bind
 * the editor to the document and draw the others' carets with `user`'s own `{ id, name, avatarUrl }` alone, then that
 * the document is ready, or that the server refused to let the user join it. Returns what stops it.
 */
export function collaborate(
    target: CollaborationTarget,
    extensions: AnyExtension[],
    user: Pick<PanelUser, 'id' | 'name' | 'avatarUrl'> | null,
    update: (collaborating: Collaborating) => void,
): () => void {
    const doc = new Y.Doc();
    const provider = new CollaborationProvider(doc, httpTransport(collaborationUrl(target.record.url, target.name)), {
        seed: (fragment) => {
            const content = target.content();
            const json = typeof content === 'string' ? generateJSON(content, extensions) : content;
            prosemirrorJSONToYXmlFragment(getSchema(extensions), json, fragment);
        },
    });
    const bound: AnyExtension[] = [Collaboration.configure({ document: doc })];
    if (user) {
        bound.push(
            CollaborationCaret.configure({
                provider,
                user: { id: user.id, name: user.name, avatarUrl: user.avatarUrl },
                render: caret,
                selectionRender: (other: Caret) => ({
                    nodeName: 'span',
                    class: 'collaboration-selection',
                    style: `background-color: color-mix(in oklab, ${colorOf(other)} 25%, transparent)`,
                }),
            }),
        );
    }
    update({ extensions: bound, ready: false, seeded: false, refused: false });
    let left = false;
    void provider.ready.then(() => {
        if (!left) update({ extensions: bound, ready: true, seeded: provider.seeded, refused: provider.refused });
    });

    let leave = () => {};
    // A user whom the server refuses to let join the document doesn't listen on its channel, which it refuses too.
    void Promise.all([connectRealtime(target.broadcasting), provider.ready]).then(([client]) => {
        if (left || provider.refused) return;
        const name = `private-${collaborationChannel(target.record.presence, target.name)}`;
        const channel = client.subscribe(name);
        const refused = (error: { data?: { code?: number } }) => {
            if (error?.data?.code === CLIENT_EVENT_REFUSED) provider.withoutCarets();
        };
        client.connection.bind('error', refused);
        provider.connect(channel as unknown as CollaborationChannel);
        leave = () => {
            client.connection.unbind('error', refused);
            client.unsubscribe(name);
        };
    });
    return () => {
        left = true;
        provider.destroy();
        leave();
    };
}

type Caret = { id?: unknown; name?: unknown };

function colorOf(user: Caret): string {
    const key = String(user.id ?? user.name ?? '');
    let hash = 0;
    for (const char of key) hash = (hash * 31 + char.charCodeAt(0)) | 0;
    return `var(${CARET_COLORS[Math.abs(hash) % CARET_COLORS.length]})`;
}

/** Another user's caret: a coloured bar with their name above it. */
function caret(user: Caret): HTMLElement {
    const color = colorOf(user);
    const bar = document.createElement('span');
    bar.className = 'collaboration-caret';
    bar.style.borderColor = color;
    const label = document.createElement('span');
    label.className = 'collaboration-caret-label';
    label.style.backgroundColor = color;
    label.textContent = typeof user.name === 'string' ? user.name : '';
    bar.append(label);
    return bar;
}
