// @vitest-environment jsdom
import type { RichEditor } from '@halogenhq/core';
import { fromBase64, toBase64 } from '@halogenhq/core/collaboration';
import type { FormDataConvertible } from '@inertiajs/core';
import { http, usePage } from '@inertiajs/react';
import { getSchema } from '@tiptap/core';
import StarterKit from '@tiptap/starter-kit';
import { prosemirrorJSONToYXmlFragment } from '@tiptap/y-tiptap';
import { cleanup, render, screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import * as Y from 'yjs';
import translations from '../../../../../../crates/halogen/resources/lang/en.json';
import { RichEditorField } from '@/components/fields/rich-editor';
import { LiveFieldsContext, type LiveFields } from '@/components/presence-avatars';
import { connectRealtime } from '@/lib/realtime';

vi.mock('@/lib/realtime', async (original) => ({
    ...(await original<typeof import('@/lib/realtime')>()),
    connectRealtime: vi.fn(),
}));

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

const body = {
    name: 'body',
    label: 'Body',
    required: false,
    collaborative: true,
    toolbarButtons: [['bold'], ['undo', 'redo']] as RichEditor['toolbarButtons'],
    fileAttachmentsAcceptedFileTypes: [],
} satisfies RichEditor;

const live: LiveFields = {
    focusedOn: () => [],
    conflictOf: () => undefined,
    review: () => {},
    record: { url: '/admin/posts/7', presence: 'halogen.admin.posts.7' },
};

/** A draft that holds `text` in one paragraph, as another browser started it. */
function draft(text: string): string {
    const doc = new Y.Doc();
    const json = { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text }] }] };
    prosemirrorJSONToYXmlFragment(getSchema([StarterKit]), json, doc.getXmlFragment('default'));
    return toBase64(Y.encodeStateAsUpdate(doc));
}

/** Renders a collaborative editor in a record's live form, with the draft that the sync route holds. */
function collaborative(stored: string | null) {
    vi.mocked(usePage).mockReturnValue({
        props: {
            panel: { locale: 'en', path: 'admin', broadcasting: { key: 'key', wsHost: 'ws', wsPort: 8080 } },
            auth: { user: { id: 1, name: 'Ann', email: 'ann@forge.test', avatarUrl: null } },
            translations,
        },
    } as unknown as ReturnType<typeof usePage>);
    const channel = { subscribed: true, bind: vi.fn(), unbind: vi.fn(), trigger: vi.fn(() => true) };
    const client = {
        subscribe: vi.fn(() => channel),
        unsubscribe: vi.fn(),
        connection: { bind: vi.fn(), unbind: vi.fn() },
    };
    vi.mocked(connectRealtime).mockResolvedValue(client as never);
    const request = vi.fn(async ({ method }: { method: string }) => ({
        data: JSON.stringify(method === 'get' ? { update: stored } : { accepted: true }),
    }));
    vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
    const onChange = vi.fn<(value: FormDataConvertible) => void>();
    render(
        <LiveFieldsContext value={live}>
            <RichEditorField component={body} value="<p>Saved</p>" onChange={onChange} id="body" disabled={false} />
        </LiveFieldsContext>,
    );
    return { onChange, request, client };
}

describe('a collaborative RichEditor', () => {
    it("edits the record's draft, which the form takes, on the field's channel", async () => {
        const { onChange, request, client } = collaborative(draft('From the draft'));

        // The editor starts again once it binds the document, so each look finds it anew.
        const editor = () => screen.getByRole('textbox', { name: 'Body' });
        await waitFor(() => expect(editor().innerHTML).toContain('From the draft'));
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith('<p>From the draft</p>'));
        expect(request).toHaveBeenCalledWith(
            expect.objectContaining({ method: 'get', url: '/admin/posts/7/fields/body/collaboration' }),
        );
        await waitFor(() =>
            expect(client.subscribe).toHaveBeenCalledWith('private-halogen-collaboration.admin.posts.7.body'),
        );
        expect(screen.getByRole('button', { name: 'Undo' })).toBeTruthy();
    });

    it('starts the draft from the saved value, which leaves the form as it was', async () => {
        const { onChange, request } = collaborative(null);

        const editor = () => screen.getByRole('textbox', { name: 'Body' });
        await waitFor(() => expect(editor().innerHTML).toContain('Saved'));
        await waitFor(() => expect(editor().getAttribute('contenteditable')).toBe('true'));
        const sent = request.mock.calls.map(([config]) => config as { method: string; data?: string });
        const initial = sent.find(({ method }) => method === 'post');
        const update = JSON.parse(initial!.data!) as { update: string; initial: boolean };
        expect(update.initial).toBe(true);
        const seeded = new Y.Doc();
        Y.applyUpdate(seeded, fromBase64(update.update));
        expect(seeded.getXmlFragment('default').toString()).toContain('Saved');
        expect(onChange).not.toHaveBeenCalled();
    });
});
