// @vitest-environment jsdom
import type { RichEditor } from '@halogenhq/core';
import type { Editor } from '@tiptap/core';
import { http } from '@inertiajs/svelte';
import { screen, waitFor, within } from '@testing-library/svelte';
import { fireEvent } from '@/test/events';
import { act, cleanup } from '@/test/draw.svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { component, part } from '@/test/parts';
import { RichEditorField as LoadedField } from '@/components/fields/rich-editor';
import type { RichEditorProps } from '@/components/fields/rich-editor/props';
import Suspense from '@/components/suspense.svelte';
import { base, controlled, framed } from '@/test/fields';

// Under the boundary that a form gives it, which waits for the host's extensions.
const RichEditorField = framed(
    component((props: RichEditorProps) => () => part(Suspense, {}, () => part(LoadedField, props))),
);

afterEach(cleanup);

describe('RichEditorField', () => {
    const body = {
        ...base,
        name: 'body',
        label: 'Body',
        nullable: true,
        toolbarButtons: [['bold', 'link'], ['horizontalRule', 'attachFiles'], ['undo']] as RichEditor['toolbarButtons'],
        fileAttachmentsAcceptedFileTypes: ['image/png'],
        fileAttachmentsMaxSize: 1,
    } satisfies RichEditor;

    it('shows the HTML, writes what the toolbar changes, and takes a value from elsewhere', async () => {
        const { onChange, set } = controlled('<p>Hello</p>', (props) =>
            part(RichEditorField, { component: body, ...props }),
        );
        const editor = await screen.findByRole('textbox', { name: 'Body' });
        expect(editor.innerHTML).toContain('<p>Hello</p>');
        expect(screen.getByRole('toolbar', { name: 'Formatting of Body' })).toBeTruthy();
        const bold = screen.getByRole('button', { name: 'Bold' });
        expect(bold.getAttribute('aria-pressed')).toBe('false');
        expect(bold.classList, "a coarse pointer's target high").toContain('pointer-coarse:h-11');
        await fireEvent.click(screen.getByRole('button', { name: 'Horizontal rule' }));
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith(expect.stringContaining('<hr>')));
        await set('<p>Reset</p>');
        await waitFor(() => expect(editor.innerHTML).toContain('<p>Reset</p>'));
        await set(null);
        await waitFor(() => expect(editor.textContent).toBe(''));
    });

    it('names the popover of its link', async () => {
        controlled('<p>Hello</p>', (props) => part(RichEditorField, { component: body, ...props }));
        await fireEvent.click(await screen.findByRole('button', { name: 'Link' }));
        const popover = await screen.findByRole('dialog', { name: 'Link' });
        expect(popover.getAttribute('aria-labelledby')).toBeNull();
    });

    it('reads as read-only and as disabled, without a toolbar, as the other controls do', async () => {
        const look = async (component: RichEditor, disabled = false) => {
            controlled('<p>Hello</p>', (props) => part(RichEditorField, { component, ...props }), { disabled });
            const editor = await screen.findByRole('textbox', { name: 'Body' });
            const state = {
                framed: editor.closest('[data-slot="input-group"]') !== null,
                disabled: editor.getAttribute('aria-disabled'),
                readOnly: editor.getAttribute('aria-readonly'),
                editable: editor.getAttribute('contenteditable'),
                toolbar: screen.queryByRole('toolbar') !== null,
                minHeight: editor.style.minHeight,
            };
            cleanup();
            return state;
        };
        const readOnly = await look({ ...body, readOnly: true });
        expect(readOnly).toMatchObject({ disabled: null, readOnly: 'true', editable: 'false', toolbar: false });
        const disabled = await look(body, true);
        expect(disabled).toMatchObject({ disabled: 'true', readOnly: null, editable: 'false', toolbar: false });
        expect([readOnly.framed, disabled.framed]).toEqual([true, true]);
        // A locked editor is as tall as its text, with no room kept for writing.
        expect([readOnly.minHeight, disabled.minHeight]).toEqual(['', '']);
        expect((await look(body)).minHeight).toBe('var(--editor-min-height)');
    });

    it('attaches an uploaded image with its token, and keeps one too large from uploading', async () => {
        const request = vi.fn().mockResolvedValue({ status: 200, data: '{"token":"tok"}', headers: {} });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        URL.createObjectURL = vi.fn(() => 'blob:preview');
        const end = vi.fn();
        const { onChange } = controlled(null, (props) =>
            part(RichEditorField, { component: body, target: { resource: 'posts' }, trackUpload: () => end, ...props }),
        );
        await screen.findByRole('textbox', { name: 'Body' });
        const input = document.querySelector<HTMLInputElement>('input[type=file]')!;
        expect(input.accept).toBe('image/png');
        const large = new File(['x'.repeat(2048)], 'large.png', { type: 'image/png' });
        await fireEvent.change(input, { target: { files: [large] } });
        expect((await screen.findByRole('alert')).textContent).toBe('The file is over 1 kB. Choose a smaller one.');
        expect(request).not.toHaveBeenCalled();
        await fireEvent.change(input, { target: { files: [new File(['png'], 'a.png', { type: 'image/png' })] } });
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith(expect.stringContaining('data-id="tok"')));
        const sent = new URL((request.mock.calls[0][0] as { url: string }).url, 'https://forge.test');
        expect([sent.searchParams.get('resource'), sent.searchParams.get('field')]).toEqual(['posts', 'body']);
        expect(end).toHaveBeenCalledTimes(1);
    });

    it('keeps every image attached, at once and one after the other', async () => {
        let uploads = 0;
        const request = vi.fn(async () => ({ status: 200, data: `{"token":"tok${++uploads}"}`, headers: {} }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        URL.createObjectURL = vi.fn(() => 'blob:preview');
        const { onChange } = controlled(null, (props) =>
            part(RichEditorField, { component: body, target: { resource: 'posts' }, ...props }),
        );
        await screen.findByRole('textbox', { name: 'Body' });
        const input = document.querySelector<HTMLInputElement>('input[type=file]')!;
        const image = (name: string) => new File(['png'], name, { type: 'image/png' });
        const tokens = () => String(onChange.mock.lastCall?.[0]).match(/tok\d/g);
        await fireEvent.change(input, { target: { files: [image('a.png'), image('b.png')] } });
        await waitFor(() => expect(tokens()).toEqual(['tok1', 'tok2']));
        await fireEvent.change(input, { target: { files: [image('c.png')] } });
        await waitFor(() => expect(tokens()).toEqual(['tok1', 'tok2', 'tok3']));
        await fireEvent.click(screen.getByRole('button', { name: 'Horizontal rule' }));
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith(expect.stringContaining('<hr>')));
        expect(onChange.mock.lastCall?.[0]).toMatch(/^(<img[^>]*>){3}<hr>/);
    });

    const article = {
        ...body,
        toolbarButtons: [
            ['bold', { label: 'Heading', tools: ['h2', 'h3'], textualButtons: true }],
            ['textColor', 'table', 'details'],
            ['undo'],
        ],
        textColors: [{ name: 'red', label: 'Red', color: '#dc2626', darkColor: '#f87171' }],
    } satisfies RichEditor;

    async function choose(trigger: string, item: string, role = 'menuitem') {
        await act(async () => fireEvent.click(screen.getByRole('button', { name: trigger })));
        const option = await screen.findByRole(role, { name: item });
        await act(async () => fireEvent.click(option));
    }

    it('runs the tools of a dropdown and colors the text from its menu', async () => {
        const { onChange } = controlled('<p>Hello</p>', (props) =>
            part(RichEditorField, { component: article, ...props }),
        );
        const editor = await screen.findByRole('textbox', { name: 'Body' });
        expect(screen.queryByRole('button', { name: 'Heading 2' })).toBeNull();
        await choose('Heading', 'Heading 2', 'menuitemcheckbox');
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith(expect.stringContaining('<h2>Hello</h2>')));

        await act(() => {
            editor.focus();
            document.getSelection()?.selectAllChildren(editor.querySelector('h2')!);
            document.dispatchEvent(new Event('selectionchange'));
        });
        await choose('Text color', 'Red', 'menuitemradio');
        await waitFor(() =>
            expect(onChange).toHaveBeenLastCalledWith(
                expect.stringMatching(
                    /^<h2><span data-color="red" style="color: light-dark\(.+\);?">Hello<\/span><\/h2>/,
                ),
            ),
        );
    });

    it('inserts a table and a collapsible section, whose toggle is named', async () => {
        const { onChange } = controlled(null, (props) => part(RichEditorField, { component: article, ...props }));
        await screen.findByRole('textbox', { name: 'Body' });
        await fireEvent.click(screen.getByRole('button', { name: 'Table' }));
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith(expect.stringContaining('<table')));
        expect(screen.getByRole('button', { name: 'Table' }).getAttribute('aria-disabled')).toBe('true');
        await fireEvent.click(screen.getByRole('button', { name: 'Collapsible section' }));
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith(expect.stringContaining('<details>')));
        const toggle = await screen.findByRole('button', { name: 'Expand the section' });
        expect(toggle.getAttribute('aria-expanded')).toBe('false');
    });

    it("moves the groups that don't fit the toolbar's width into its overflow menu", async () => {
        const width = vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockImplementation(function (
            this: HTMLElement,
        ) {
            return { width: this.dataset.group ? 100 : 32 } as DOMRect;
        });
        const room = vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(250);
        controlled('<p>Hello</p>', (props) => part(RichEditorField, { component: article, ...props }));
        await screen.findByRole('textbox', { name: 'Body' });
        await waitFor(() => expect(screen.queryByRole('button', { name: 'Undo' })).toBeNull());
        expect(screen.getByRole('button', { name: 'Table' })).toBeTruthy();
        await act(async () => fireEvent.click(screen.getByRole('button', { name: 'More formatting' })));
        const undo = await screen.findByRole('menuitem', { name: 'Undo' });
        expect(undo.getAttribute('aria-disabled')).toBe('true');
        width.mockRestore();
        room.mockRestore();
    });

    it('keeps every group in the menu of a toolbar too narrow for one, however often it is measured', async () => {
        const measures: (() => void)[] = [];
        vi.stubGlobal(
            'ResizeObserver',
            class {
                constructor(measure: () => void) {
                    measures.push(measure);
                }
                observe() {}
                unobserve() {}
                disconnect() {}
            },
        );
        const width = vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockImplementation(function (
            this: HTMLElement,
        ) {
            if (this.closest('[hidden]')) return { width: 0 } as DOMRect;
            return { width: this.dataset.group ? 100 : 32 } as DOMRect;
        });
        const room = vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(120);
        controlled('<p>Hello</p>', (props) => part(RichEditorField, { component: article, ...props }));
        await screen.findByRole('textbox', { name: 'Body' });
        await waitFor(() => expect(screen.queryByRole('button', { name: 'Bold' })).toBeNull());
        await act(() => measures.forEach((measure) => measure()));
        expect(screen.queryByRole('button', { name: 'Bold' })).toBeNull();
        width.mockRestore();
        room.mockRestore();
        vi.unstubAllGlobals();
    });

    const letter = {
        ...body,
        toolbarButtons: [['bold'], ['customBlocks', 'mergeTags']],
        customBlocks: [{ id: 'quote', label: 'Quote' }],
        mentions: true,
        mergeTags: [{ name: 'first_name', label: 'First name' }],
    } satisfies RichEditor;

    it('inserts a merge tag from its menu, by its name', async () => {
        const { onChange } = controlled('<p>Hi</p>', (props) =>
            part(RichEditorField, { component: letter, resourceUrl: '/admin/issues', ...props }),
        );
        await screen.findByRole('textbox', { name: 'Body' });
        await choose('Insert a merge tag', 'First name');
        await waitFor(() =>
            expect(onChange).toHaveBeenLastCalledWith(
                expect.stringContaining('<span data-type="mergeTag" data-id="first_name">{{ First name }}</span>'),
            ),
        );
    });

    it('shows a custom block as the server previews it, and inserts one through its form', async () => {
        const posted: string[] = [];
        const request = vi.fn(async ({ method, url }: { method: string; url: string }) => {
            if (method === 'get') {
                const form = { components: [], columns: null };
                return { status: 200, data: JSON.stringify({ heading: 'Quote', form }), headers: {} };
            }
            posted.push(url);
            return { status: 200, data: '{"config":{"source":"Ada"},"preview":"<aside>Ada</aside>"}', headers: {} };
        });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const stored =
            '<div data-type="customBlock" data-id="quote" data-config="{&quot;source&quot;:&quot;Ada&quot;}"></div>';
        const { onChange } = controlled(stored, (props) =>
            part(RichEditorField, { component: letter, resourceUrl: '/admin/posts', ...props }),
        );
        expect((await screen.findByText('Ada')).tagName).toBe('ASIDE');
        expect(screen.getByRole('button', { name: 'Edit the Quote' })).toBeTruthy();
        await choose('Insert a block', 'Quote');
        const dialog = await screen.findByRole('dialog', { name: 'Quote' });
        await act(async () => fireEvent.click(await within(dialog).findByRole('button', { name: 'Apply' })));
        await waitFor(() =>
            expect(onChange).toHaveBeenLastCalledWith(
                expect.stringMatching(
                    /(<div data-type="customBlock" data-id="quote" data-config="\{&quot;source&quot;:&quot;Ada&quot;\}"><\/div>.*){2}/,
                ),
            ),
        );
        // The stored block is previewed as it is, and the inserted one through its form's rules.
        expect(posted).toEqual([
            '/admin/posts/fields/body/blocks/quote/preview',
            '/admin/posts/fields/body/blocks/quote',
        ]);
    });

    // As a person's typing reaches TipTap: as one transaction.
    async function typeInEditor(editor: HTMLElement, text: string) {
        await act(() => {
            editor.focus();
            (editor as HTMLElement & { editor: Editor }).editor.commands.insertContent(text);
        });
    }

    it('mentions a record that the server finds, chosen with Enter, in one paragraph', async () => {
        const request = vi.fn(async () => ({ status: 200, data: '[{"value":"7","label":"Ann"}]', headers: {} }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const { onChange } = controlled('<p>Hi</p>', (props) =>
            part(RichEditorField, { component: letter, resourceUrl: '/admin/posts', ...props }),
        );
        const editor = await screen.findByRole('textbox', { name: 'Body' });
        await act(() => (editor as HTMLElement & { editor: Editor }).editor.commands.focus('end'));
        await typeInEditor(editor, ' @an');
        const option = await screen.findByRole('option', { name: 'Ann' });
        expect(screen.getByRole('listbox', { name: 'Suggestions' })).toBeTruthy();
        expect(option.closest('[popover]')).toBeTruthy();
        expect(request).toHaveBeenCalledWith(expect.objectContaining({ url: '/admin/posts/fields/body/mentions' }));
        await act(async () => fireEvent.keyDown(editor, { key: 'Enter' }));
        await waitFor(() =>
            expect(onChange).toHaveBeenLastCalledWith(
                expect.stringMatching(
                    /^<p>Hi <span data-type="mention" data-id="7" data-label="Ann"[^>]*>@Ann<\/span> <\/p>$/,
                ),
            ),
        );
    });

    it('closes the suggestions on Escape and keeps what was typed', async () => {
        const { onChange } = controlled('<p></p>', (props) =>
            part(RichEditorField, { component: letter, resourceUrl: '/admin/issues', ...props }),
        );
        const editor = await screen.findByRole('textbox', { name: 'Body' });
        await typeInEditor(editor, '{{fi');
        expect(await screen.findByRole('option', { name: 'First name' })).toBeTruthy();
        await act(async () => fireEvent.keyDown(editor, { key: 'Escape' }));
        await waitFor(() => expect(screen.queryByRole('option', { name: 'First name' })).toBeNull());
        expect(onChange).toHaveBeenLastCalledWith('<p>{{fi</p>');
    });

    it('inserts a merge tag typed after {{, matched by its name', async () => {
        const { onChange } = controlled('<p></p>', (props) =>
            part(RichEditorField, { component: letter, resourceUrl: '/admin/issues', ...props }),
        );
        const editor = await screen.findByRole('textbox', { name: 'Body' });
        await typeInEditor(editor, '{{first_');
        await act(async () => fireEvent.click(await screen.findByRole('option', { name: 'First name' })));
        await waitFor(() =>
            expect(onChange).toHaveBeenLastCalledWith(
                expect.stringContaining('<span data-type="mergeTag" data-id="first_name">{{ First name }}</span>'),
            ),
        );
    });

    it('asks for the alternative text of the image that the user selects', async () => {
        const { onChange } = controlled('<p>One</p><img src="/a.png" alt="a.png">', (props) =>
            part(RichEditorField, { component: body, ...props }),
        );
        const editor = await screen.findByRole('textbox', { name: 'Body' });
        await act(() => void (editor as HTMLElement & { editor: Editor }).editor.commands.setNodeSelection(5));
        await fireEvent.click(await screen.findByRole('button', { name: 'Alternative text' }));
        const popover = await screen.findByRole('dialog', { name: 'Alternative text' });
        const text = within(popover).getByRole('textbox', { name: 'Alternative text' }) as HTMLInputElement;
        expect(text.value).toBe('a.png');
        await fireEvent.input(text, { target: { value: 'A map of the venue' } });
        await fireEvent.click(within(popover).getByRole('button', { name: 'Apply' }));
        await waitFor(() =>
            expect(onChange).toHaveBeenLastCalledWith(
                expect.stringContaining('<img src="/a.png" alt="A map of the venue">'),
            ),
        );
    });
});
