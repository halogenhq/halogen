// @vitest-environment jsdom
import type { Component, Resource, RichEditor } from '@halogenhq/core';
import { COLLABORATION_UPDATED } from '@halogenhq/core';
import { fromBase64, toBase64 } from '@halogenhq/core/collaboration';
import type { LiveFields } from '@halogenhq/core/realtime';
import { HttpResponseError, type FormDataConvertible } from '@inertiajs/core';
import { http, router, usePage } from '@inertiajs/react';
import { generateJSON, getSchema } from '@tiptap/core';
import StarterKit from '@tiptap/starter-kit';
import { prosemirrorJSONToYXmlFragment } from '@tiptap/y-tiptap';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import * as Y from 'yjs';
import { RichEditorField as BareRichEditorField } from '@/components/fields/rich-editor';
import { LiveFieldsContext } from '@/components/presence-avatars';
import { ResourceForm } from '@/components/form/resource-form';
import { realtime } from '@/lib/realtime';
import { english } from '@/test/catalog';
import { framed } from '@/test/fields';

const RichEditorField = framed(BareRichEditorField);

vi.mock('@/lib/realtime', () => ({ realtime: { connect: vi.fn() } }));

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

// The body of a write to the draft, which Inertia's client sends as JSON.
type DraftWrite = { update: string; initial: boolean };

// As another browser started it.
function draft(html: string): string {
    const doc = new Y.Doc();
    const json = generateJSON(html, [StarterKit]);
    prosemirrorJSONToYXmlFragment(getSchema([StarterKit]), json, doc.getXmlFragment('default'));
    return toBase64(Y.encodeStateAsUpdate(doc));
}

// `refused` is a sync route that doesn't let the user join the document. A `disabled` editor is one that a condition
// disables.
function collaborative(
    stored: string | null,
    {
        value = '<p>Saved</p>',
        urls,
        refused = false,
        disabled = false,
    }: { value?: string; urls?: Record<string, string>; refused?: boolean; disabled?: boolean } = {},
) {
    vi.mocked(usePage).mockReturnValue({
        props: {
            panel: {
                locale: 'en',
                catalogUrl: english,
                path: 'admin',
                broadcasting: { key: 'key', wsHost: 'ws', wsPort: 8080 },
            },
            auth: { user: { id: 1, name: 'Ann', email: 'ann@forge.test', avatarUrl: null } },
        },
    } as unknown as ReturnType<typeof usePage>);
    const channel = { subscribed: true, bind: vi.fn(), unbind: vi.fn(), trigger: vi.fn(() => true) };
    const client = {
        subscribe: vi.fn(() => channel),
        unsubscribe: vi.fn(),
        connection: { bind: vi.fn(), unbind: vi.fn() },
    };
    vi.mocked(realtime.connect).mockResolvedValue(client as never);
    const request = vi.fn(async ({ method }: { method: string }) => {
        if (refused) throw new HttpResponseError('Forbidden', { status: 403, data: '', headers: {} });
        return { data: JSON.stringify(method === 'get' ? { update: stored } : { accepted: true }) };
    });
    vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
    const onChange = vi.fn<(value: FormDataConvertible) => void>();
    render(
        <LiveFieldsContext value={live}>
            <RichEditorField
                component={body}
                value={value}
                urls={urls}
                onChange={onChange}
                id="body"
                disabled={disabled}
            />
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
        const sent = request.mock.calls.map(([config]) => config as { method: string; data?: DraftWrite });
        const update = sent.find(({ method }) => method === 'post')!.data!;
        expect(update.initial).toBe(true);
        const seeded = new Y.Doc();
        Y.applyUpdate(seeded, fromBase64(update.update));
        expect(seeded.getXmlFragment('default').toString()).toContain('Saved');
        expect(onChange).not.toHaveBeenCalled();
    });

    it('leaves the form as it was over a draft that holds its value, whose HTML the editor writes its own way', async () => {
        // The server writes a link's attributes in this order, and the editor ends a list with an empty paragraph.
        const value =
            '<p>Read <a target="_blank" href="https://forge.test/guides" rel="noopener noreferrer nofollow">the guides</a></p>' +
            '<ul><li><p>One</p></li></ul>';
        const { onChange } = collaborative(draft(value), { value });

        const editor = () => screen.getByRole('textbox', { name: 'Body' });
        await waitFor(() => expect(editor().innerHTML).toContain('the guides'));
        await waitFor(() => expect(editor().getAttribute('contenteditable')).toBe('true'));
        expect(onChange).not.toHaveBeenCalled();
    });

    it("shows an attached image from the record's URL, which the draft never holds", async () => {
        const signed = 'https://forge.test/storage/posts/a.png?signature=abc';
        const { request } = collaborative(null, {
            value: '<p>Saved</p><img alt="A diagram" data-id="posts/a.png">',
            urls: { 'posts/a.png': signed },
        });

        await waitFor(() => expect(screen.getByRole('img', { name: 'A diagram' }).getAttribute('src')).toBe(signed));
        await waitFor(() => expect(request.mock.calls.some(([config]) => config.method === 'post')).toBe(true));
        const sent = request.mock.calls.map(([config]) => config as { method: string; data?: DraftWrite });
        const update = sent.find(({ method }) => method === 'post')!.data!;
        const seeded = new Y.Doc();
        Y.applyUpdate(seeded, fromBase64(update.update));
        const stored = seeded.getXmlFragment('default').toString();
        expect(stored).toContain('posts/a.png');
        expect(stored).not.toContain('signature');
    });

    it('is a plain editor for a user whom the server refuses to let join the document', async () => {
        const { onChange, client } = collaborative(draft('From the draft'), { refused: true });

        const editor = () => screen.getByRole('textbox', { name: 'Body' });
        await waitFor(() => expect(editor().getAttribute('contenteditable')).toBe('true'));
        expect(editor().innerHTML).toContain('Saved');
        expect(client.subscribe).not.toHaveBeenCalled();
        expect(onChange).not.toHaveBeenCalled();
    });

    it('joins no document while disabled, which the server would refuse', async () => {
        const { request, client } = collaborative(draft('From the draft'), { disabled: true });

        const editor = screen.getByRole('textbox', { name: 'Body' });
        await waitFor(() => expect(editor.innerHTML).toContain('Saved'));
        expect(editor.getAttribute('aria-disabled')).toBe('true');
        expect(request).not.toHaveBeenCalled();
        expect(client.subscribe).not.toHaveBeenCalled();
    });
});

type Handlers = Map<string, Set<(data: unknown) => void>>;

// Keeps a record's draft as the sync route does, and relays each update that it takes on the document's channel.
class DraftServer {
    draft: Uint8Array | null = null;
    private readonly browsers: Handlers[] = [];

    readonly request = vi.fn(
        async ({ method, data, params }: { method: string; data?: DraftWrite; params?: { state_vector?: string } }) => {
            if (method === 'get') {
                const update =
                    this.draft && params?.state_vector
                        ? Y.diffUpdate(this.draft, fromBase64(params.state_vector))
                        : this.draft;
                return { data: JSON.stringify({ update: update && toBase64(update) }) };
            }
            const sent = data!;
            if (sent.initial === (this.draft !== null)) return { data: JSON.stringify({ accepted: false }) };
            const update = fromBase64(sent.update);
            this.draft = this.draft ? Y.mergeUpdates([this.draft, update]) : update;
            this.emit(COLLABORATION_UPDATED, { update: sent.update });
            return { data: JSON.stringify({ accepted: true }) };
        },
    );

    // Its channel hears what the others send.
    client() {
        const handlers: Handlers = new Map();
        this.browsers.push(handlers);
        const channel = {
            subscribed: true,
            bind: (event: string, callback: (data: unknown) => void) => {
                if (!handlers.has(event)) handlers.set(event, new Set());
                handlers.get(event)!.add(callback);
            },
            unbind: (event: string, callback: (data: unknown) => void) => handlers.get(event)?.delete(callback),
            trigger: (event: string, data: unknown) => {
                this.emit(event, data, handlers);
                return true;
            },
        };
        return { subscribe: () => channel, unsubscribe: vi.fn(), connection: { bind: vi.fn(), unbind: vi.fn() } };
    }

    // As XML.
    text() {
        const doc = new Y.Doc();
        Y.applyUpdate(doc, this.draft!);
        return doc.getXmlFragment('default').toString();
    }

    private emit(event: string, data: unknown, except?: Handlers) {
        for (const handlers of this.browsers) {
            if (handlers !== except) for (const callback of handlers.get(event) ?? []) callback(data);
        }
    }
}

describe('two editors of one record', () => {
    it("merge their edits through the draft, and each form takes the other's", async () => {
        const server = new DraftServer();
        vi.spyOn(http, 'getClient').mockReturnValue({ request: server.request } as unknown as ReturnType<
            typeof http.getClient
        >);
        vi.mocked(realtime.connect).mockImplementation(async () => server.client() as never);
        const field = {
            ...body,
            toolbarButtons: [['blockquote', 'horizontalRule']] as RichEditor['toolbarButtons'],
        } satisfies RichEditor;
        const open = (id: number, name: string) => {
            vi.mocked(usePage).mockReturnValue({
                props: {
                    panel: {
                        locale: 'en',
                        catalogUrl: english,
                        path: 'admin',
                        broadcasting: { key: 'key', wsHost: 'ws', wsPort: 8080 },
                    },
                    auth: { user: { id, name, email: `${name.toLowerCase()}@forge.test`, avatarUrl: null } },
                },
            } as unknown as ReturnType<typeof usePage>);
            const onChange = vi.fn<(value: FormDataConvertible) => void>();
            const { container } = render(
                <LiveFieldsContext value={live}>
                    <RichEditorField
                        component={field}
                        value="<p>Saved</p>"
                        onChange={onChange}
                        id="body"
                        disabled={false}
                    />
                </LiveFieldsContext>,
            );
            const editor = () => within(container).getByRole('textbox', { name: 'Body' });
            return { container, onChange, editor };
        };

        const ann = open(1, 'Ann');
        await waitFor(() => expect(ann.editor().getAttribute('contenteditable')).toBe('true'));
        const bob = open(2, 'Bob');
        await waitFor(() => expect(bob.editor().getAttribute('contenteditable')).toBe('true'));
        await waitFor(() => expect(bob.editor().innerHTML).toContain('Saved'));

        fireEvent.click(within(ann.container).getByRole('button', { name: 'Horizontal rule' }));
        fireEvent.click(within(bob.container).getByRole('button', { name: 'Quote' }));

        // Which edit comes first in the merged document depends on the two documents' client ids, never on timing.
        const last = (onChange: typeof ann.onChange) => onChange.mock.lastCall?.[0];
        await waitFor(() => {
            expect(server.text()).toContain('<blockquote><paragraph>Saved</paragraph></blockquote>');
            expect(server.text()).toContain('<horizontalrule></horizontalrule>');
            expect(last(ann.onChange)).toMatch(/<blockquote><p>Saved<\/p><\/blockquote>/);
            expect(last(ann.onChange)).toContain('<hr>');
            expect(last(bob.onChange)).toBe(last(ann.onChange));
        });
        const caret = await within(ann.container).findByText('Bob');
        expect(caret.closest('.collaboration-caret'), "each editor draws the other's caret").toBeTruthy();
    });
});

describe('a collaborative field in a form that autosaves', () => {
    it("starts no autosave with the shared document's edits, which another field's change does", async () => {
        const server = new DraftServer();
        vi.spyOn(http, 'getClient').mockReturnValue({ request: server.request } as unknown as ReturnType<
            typeof http.getClient
        >);
        vi.mocked(realtime.connect).mockImplementation(async () => server.client() as never);
        const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
        const autosaves = () => visit.mock.calls.filter(([url]) => String(url).includes('_autosave=1'));
        const field = {
            ...body,
            toolbarButtons: [['blockquote', 'horizontalRule']] as RichEditor['toolbarButtons'],
        } satisfies RichEditor;
        const page = (id: number, name: string) =>
            vi.mocked(usePage).mockReturnValue({
                url: '/admin/posts/7/edit',
                props: {
                    panel: {
                        locale: 'en',
                        catalogUrl: english,
                        path: '/admin',
                        broadcasting: { key: 'key', wsHost: 'ws', wsPort: 8080 },
                    },
                    auth: { user: { id, name, email: `${name.toLowerCase()}@forge.test`, avatarUrl: null } },
                    presence: 'halogen.admin.posts.7',
                },
            } as unknown as ReturnType<typeof usePage>);
        const posts = {
            slug: 'posts',
            modelLabel: 'post',
            recordRouteKeyName: 'id',
            recordTitleAttribute: 'title',
            autosave: 1000,
            form: {
                columns: {},
                components: [
                    { component: 'TextInput', name: 'title', label: 'Title', required: true },
                    { component: 'RichEditor', ...field },
                ] as Component[],
            },
            table: {},
        } as unknown as Resource;

        // Ann writes in the post's edit form, and Bob in the post's shared document beside her, both within the delay
        // since her form opened.
        page(1, 'Ann');
        const opened = Date.now();
        const ann = render(<ResourceForm resource={posts} record={{ id: 7, title: 'Spring', body: '<p>Saved</p>' }} />);
        const annEditor = () => within(ann.container).getByRole('textbox', { name: 'Body' });
        await waitFor(() => expect(annEditor().getAttribute('contenteditable')).toBe('true'));
        fireEvent.click(within(ann.container).getByRole('button', { name: 'Horizontal rule' }));
        await waitFor(() => expect(server.text()).toContain('<horizontalrule></horizontalrule>'));
        page(2, 'Bob');
        const bob = render(
            <LiveFieldsContext value={live}>
                <RichEditorField
                    component={field}
                    value="<p>Saved</p>"
                    onChange={() => {}}
                    id="body"
                    disabled={false}
                />
            </LiveFieldsContext>,
        );
        const bobEditor = () => within(bob.container).getByRole('textbox', { name: 'Body' });
        await waitFor(() => expect(bobEditor().getAttribute('contenteditable')).toBe('true'));

        fireEvent.click(within(bob.container).getByRole('button', { name: 'Horizontal rule' }));
        await waitFor(() => expect(annEditor().innerHTML.match(/<hr>/g)).toHaveLength(2));
        await new Promise((resolve) => setTimeout(resolve, Math.max(0, opened + 1300 - Date.now())));
        expect(autosaves(), 'the shared edits stay in the draft, past the delay since the form opened').toEqual([]);

        fireEvent.change(within(ann.container).getByRole('textbox', { name: 'Title' }), {
            target: { value: 'Spring issue' },
        });
        await waitFor(() => expect(autosaves()).toHaveLength(1), { timeout: 2000 });
    });
});
