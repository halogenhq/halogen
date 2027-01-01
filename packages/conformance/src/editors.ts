import type { MarkdownEditor, RichEditor } from '@halogenhq/core';
import type { HttpRequestConfig } from '@inertiajs/core';
import { fireEvent, screen, waitFor, within } from '@testing-library/dom';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { formPage } from './form-page';
import { chooseFiles, chooser, click, find, focus, get, labelled, press, settle, tabTo, type } from './harness';
import type { Mount } from './scene';

type Tools = RichEditor['toolbarButtons'];

const image = (name: string, size = 1) => new File(['x'.repeat(size)], name, { type: 'image/png' });

const push = async (name: string) => click(await get('button', name));
const editor = () => get('textbox', 'Title');

// Selects what `node` holds, as a mouse does.
async function select(node: Node, collapsed = false) {
    const selection = document.getSelection()!;
    selection.selectAllChildren(node);
    if (collapsed) selection.collapseToEnd();
    document.dispatchEvent(new Event('selectionchange'));
    await settle();
}

// Types `text` at the end of the last line of `box`, as a browser writes it into an element that it edits.
async function typeAtEnd(box: HTMLElement, text: string, lines = 'p') {
    await focus(box);
    const line = [...box.querySelectorAll(lines)].at(-1)!;
    await select(line, true);
    const last = line.lastChild;
    const written = last instanceof Text ? last : line.insertBefore(document.createTextNode(''), last);
    written.data += text;
    document.getSelection()!.collapse(written, written.length);
    await settle();
}

export type EditorsOptions = {
    // Renders each case's scene.
    mount: Mount;
};

// Registers a Vitest test for each thing that a user does in an editor of Markdown, code or rich text. The suite reads
// what the editor writes as the form's save sends it, answers what the editor asks the server for through Inertia's
// HTTP client, and fails as `runCorpus`'s do, on a console error or an axe violation.
export function runEditors({ mount }: EditorsOptions): void {
    describe('an editor', { timeout: 20_000 }, () => {
        const form = formPage(mount);

        // jsdom has no Blob URLs, which an attached image's preview takes.
        beforeEach(() => void vi.spyOn(URL, 'createObjectURL').mockReturnValue('blob:shot'));
        afterEach(() => vi.mocked(URL.createObjectURL).mockRestore());

        // jsdom has neither event, which File Input takes a drop and a paste as.
        beforeEach(() => {
            vi.stubGlobal('DragEvent', class extends Event {});
            vi.stubGlobal('ClipboardEvent', class extends Event {});
        });
        afterEach(() => void vi.unstubAllGlobals());

        // What a drag or the clipboard carries: files, and the text beside them by its type.
        const carrying = (files: File[], text: Record<string, string> = {}) => ({
            files,
            items: files.map((file) => ({ kind: 'file', type: file.type, getAsFile: () => file })),
            types: ['Files', ...Object.keys(text)],
            getData: (type: string) => text[type] ?? '',
        });
        // Whether the editor kept the event from the browser, which would open a dropped file in place of the page.
        const drop = async (box: HTMLElement, ...files: File[]) => {
            const isKept = !fireEvent.drop(box, { dataTransfer: carrying(files) });
            await settle();
            return isKept;
        };
        const paste = async (box: HTMLElement, file: File, text?: Record<string, string>) => {
            fireEvent.paste(box, { clipboardData: carrying([file], text) });
            await settle();
        };
        // A spreadsheet copies its cells as text, as HTML and as a picture.
        const cells = { 'text/plain': 'Q1\t12', 'text/html': '<table><tr><td>Q1</td><td>12</td></tr></table>' };

        const query = ({ url }: HttpRequestConfig) =>
            Object.fromEntries(new URL(url, location.href).searchParams.entries());

        // Answers each upload with a token of its order, once the test lets it.
        function uploads() {
            let count = 0;
            const waiting: (() => void)[] = [];
            form.answers(() => new Promise((resolve) => waiting.push(() => resolve({ token: `tok${++count}` }))));
            return async () => {
                await waitFor(() => expect(waiting).not.toEqual([]));
                for (const answer of waiting.splice(0)) answer();
                await settle();
            };
        }

        describe('of Markdown', () => {
            const notes = {
                component: 'MarkdownEditor',
                nullable: true,
                toolbarButtons: [['bold', 'link'], ['attachFiles'], ['undo']] as MarkdownEditor['toolbarButtons'],
                fileAttachmentsAcceptedFileTypes: ['image/png'],
            };

            it('writes the Markdown as typed, wraps the selection from the toolbar or a shortcut, and clears', async () => {
                await form.field(notes);
                const box = (await editor()) as HTMLTextAreaElement;
                await get('toolbar', 'Formatting of Title');
                await type(box, 'Hello world');
                expect(await form.written()).toBe('Hello world');
                box.setSelectionRange(6, 11);
                await push('Bold');
                expect(await form.written()).toBe('Hello **world**');
                expect(box.value.slice(box.selectionStart, box.selectionEnd)).toBe('world');
                await press(box, 'b', { ctrlKey: true });
                expect(await form.written()).toBe('Hello world');
                await type(box, '');
                expect(await form.written()).toBeNull();
                await form.audit();
            });

            it("shows a button's name and shortcut in a tooltip as the keyboard reaches it", async () => {
                await form.field(notes);
                const bold = await get('button', 'Bold');
                expect(bold.getAttribute('aria-keyshortcuts')).toBe('Control+B');
                await tabTo(bold);
                expect((await get('tooltip')).textContent).toMatch(/Bold.*Ctrl\+B/);
            });

            it('attaches an image as Markdown with its token, which the preview shows from the file', async () => {
                const release = uploads();
                await form.field(notes, 'Look');
                const box = (await editor()) as HTMLTextAreaElement;
                box.setSelectionRange(4, 4);
                await push('Attach images');
                expect((await chooser()).accept).toBe('image/png');
                await chooseFiles(image('shot.png'));
                await push('Save changes');
                expect(form.visits, 'the save waits for the upload').toEqual([]);
                await release();
                await waitFor(() => expect(box.value).toBe('Look\n![shot.png](tok1)\n'));
                expect(form.requests.map(query)).toEqual([{ resource: 'posts', record: '1', field: 'title' }]);
                await click(await get('tab', 'Preview'));
                expect((await get('img', 'shot.png')).getAttribute('src')).toBe('blob:shot');
                expect(await form.written()).toBe('Look\n![shot.png](tok1)\n');
            });

            it('attaches an image without taking the focus from the field that the user moved on to', async () => {
                // A browser types into the element that has the focus.
                document.execCommand = (_command, _isShown, text = '') => {
                    const box = document.activeElement as HTMLTextAreaElement;
                    fireEvent.input(box, { target: { value: box.value + text } });
                    return true;
                };
                try {
                    const release = uploads();
                    await form.field(notes, 'Look');
                    const box = (await editor()) as HTMLTextAreaElement;
                    box.setSelectionRange(4, 4);
                    await chooseFiles(image('shot.png'));
                    const elsewhere = await labelled('Elsewhere');
                    await focus(elsewhere);
                    await release();
                    await waitFor(() => expect(box.value).toBe('Look\n![shot.png](tok1)\n'));
                    expect(document.activeElement).toBe(elsewhere);
                    expect(elsewhere.value).toBe('');
                    expect(await form.written()).toBe('Look\n![shot.png](tok1)\n');
                } finally {
                    Reflect.deleteProperty(document, 'execCommand');
                }
            });

            it('attaches an image that the user pastes or drops, and leaves a paste of text to the browser', async () => {
                const release = uploads();
                await form.field(notes, 'Look');
                const box = (await editor()) as HTMLTextAreaElement;
                box.setSelectionRange(4, 4);
                await paste(box, image('cells.png'), cells);
                expect(form.requests).toEqual([]);
                await paste(box, image('shot.png'));
                await release();
                await waitFor(() => expect(box.value).toBe('Look\n![shot.png](tok1)\n'));
                expect(await drop(box, image('map.png'))).toBe(true);
                await release();
                await waitFor(() => expect(box.value).toBe('Look\n![shot.png](tok1)\n![map.png](tok2)\n'));
                await drop(box, new File(['x'], 'notes.pdf', { type: 'application/pdf' }));
                await find({ text: "Can't use notes.pdf. Choose another type of file." });
                expect(form.requests).toHaveLength(2);
            });

            it('keeps the place of an image while the user writes on below it', async () => {
                const release = uploads();
                await form.field(notes, 'Look\nHere');
                const box = (await editor()) as HTMLTextAreaElement;
                box.setSelectionRange(5, 5);
                await paste(box, image('shot.png'));
                fireEvent.input(box, { target: { value: 'Look\nHere it is' } });
                await release();
                await waitFor(() => expect(box.value).toBe('Look\n![shot.png](tok1)\nHere it is'));
                expect(box.selectionEnd).toBe(box.value.length);
            });

            it('keeps a dropped file from the browser, and attaches nothing, without its button', async () => {
                await form.field({ ...notes, toolbarButtons: [['bold']] }, 'Look');
                expect(await drop(await editor(), image('shot.png'))).toBe(true);
                expect(form.requests).toEqual([]);
            });

            it('previews the Markdown without the scripts in it', async () => {
                await form.field(notes, '# Plan\n\n<img src=x onerror="alert(1)"> **bold**');
                await click(await get('tab', 'Preview'));
                const preview = (await get('heading', 'Plan')).parentElement!;
                expect(preview.querySelector('strong')?.textContent).toBe('bold');
                expect(preview.querySelector('img')?.hasAttribute('onerror')).toBe(false);
            });
        });

        describe('of code', () => {
            const code = { component: 'CodeEditor', language: 'json' };

            it('shows the text, writes what is typed, and follows a value written elsewhere', async () => {
                await form.field({ ...code, nullable: true }, '{"a": 1}');
                const box = await editor();
                expect(box.textContent).toBe('{"a": 1}');
                await typeAtEnd(box, ' ', 'div');
                expect(await form.written()).toBe('{"a": 1} ');
                await form.set({ title: 'x' });
                await waitFor(() => expect(box.textContent).toBe('x'));
                await form.audit();
                await focus(box);
                await select(box);
                await press(box, 'Backspace', { keyCode: 8 });
                expect(await form.written()).toBeNull();
            });

            it('takes nothing when read-only', async () => {
                await form.field({ ...code, readOnly: true }, 'x');
                const box = await editor();
                expect(box.getAttribute('contenteditable')).toBe('false');
                expect(box.getAttribute('aria-readonly')).toBe('true');
            });
        });

        describe('of rich text', () => {
            const body = {
                component: 'RichEditor',
                nullable: true,
                toolbarButtons: [['bold', 'link'], ['horizontalRule', 'attachFiles'], ['undo']] as Tools,
                fileAttachmentsAcceptedFileTypes: ['image/png'],
                fileAttachmentsMaxSize: 1,
            };
            const pick = async (trigger: string, item: string, role = 'menuitem') => {
                await push(trigger);
                await click(await get(role, item));
            };

            it('shows the text, writes what the toolbar changes, and follows a value written elsewhere', async () => {
                await form.field(body, '<p>Hello</p>');
                const box = await editor();
                expect(box.textContent).toBe('Hello');
                await get('toolbar', 'Formatting of Title');
                expect((await get('button', 'Bold')).getAttribute('aria-pressed')).toBe('false');
                await push('Horizontal rule');
                expect(await form.written()).toContain('<hr>');
                await push('Link');
                await get('dialog', 'Link');
                await form.audit();
                await form.set({ title: '<p>Reset</p>' });
                await waitFor(() => expect(box.textContent).toBe('Reset'));
                await form.set({ title: null });
                await waitFor(() => expect(box.textContent).toBe(''));
                expect(await form.written()).toBeNull();
            });

            it('counts the characters of the text, and not its markup', async () => {
                await form.field(
                    { ...body, maxLength: 10, belowContent: [{ type: 'characterCount' }] },
                    '<p>Salt <strong>&amp;</strong> ice</p>',
                );
                await editor();
                await find({ text: '10 / 10' });
                await form.set({ title: '<p>Salt</p><p>and ice 🧊</p>' });
                await find({ text: '13 / 10' });
            });

            it('takes nothing and has no toolbar when read-only or disabled', async () => {
                const look = async (field: object) => {
                    await form.field({ ...body, ...field }, '<p>Hello</p>');
                    const box = await editor();
                    const state = ['aria-readonly', 'aria-disabled', 'contenteditable'].map((name) =>
                        box.getAttribute(name),
                    );
                    const hasToolbar = screen.queryByRole('toolbar') !== null;
                    // Only an editor that a user writes in keeps room for more than its text.
                    const hasRoom = box.style.minHeight !== '';
                    await form.clear();
                    return [...state, hasToolbar, hasRoom];
                };
                expect(await look({ readOnly: true })).toEqual(['true', null, 'false', false, false]);
                expect(await look({ disabled: true })).toEqual([null, 'true', 'false', false, false]);
                expect(await look({})).toEqual([null, null, 'true', true, true]);
            });

            it('attaches images with their tokens, one after the other, and refuses one that is too large', async () => {
                const release = uploads();
                await form.field(body);
                await editor();
                expect((await chooser()).accept).toBe('image/png');
                await chooseFiles(image('large.png', 2048));
                await find({ text: 'The file is over 1 kB. Choose a smaller one.' });
                expect(form.requests).toEqual([]);
                const tokens = async () => String(await form.written()).match(/tok\d/g);
                await chooseFiles(image('a.png'), image('b.png'));
                await push('Save changes');
                expect(form.visits, 'the save waits for the uploads').toEqual([]);
                expect(form.requests.map(query)).toEqual([{ resource: 'posts', record: '1', field: 'title' }]);
                await release();
                await release();
                await waitFor(async () => expect(await tokens()).toEqual(['tok1', 'tok2']));
                await chooseFiles(image('c.png'));
                await release();
                await waitFor(async () => expect(await tokens()).toEqual(['tok1', 'tok2', 'tok3']));
                await push('Horizontal rule');
                expect(await form.written()).toMatch(/^(<img[^>]*>){3}<hr>/);
            });

            it('attaches an image that the user pastes or drops, and refuses the other file dropped with it', async () => {
                const release = uploads();
                await form.field(body);
                const box = await editor();
                await focus(box);
                await paste(box, image('shot.png'));
                await release();
                await waitFor(async () => expect(await form.written()).toContain('data-id="tok1"'));
                const pdf = new File(['x'], 'notes.pdf', { type: 'application/pdf' });
                expect(await drop(box, image('map.png'), pdf)).toBe(true);
                await find({ text: "Can't use notes.pdf. Choose another type of file." });
                await release();
                await waitFor(async () => expect(await form.written()).toContain('data-id="tok2"'));
                expect(form.requests).toHaveLength(2);
            });

            it('keeps a dropped file from the browser, and attaches nothing, without its button', async () => {
                await form.field({ ...body, toolbarButtons: [['bold']] }, '<p>Hello</p>');
                expect(await drop(await editor(), image('shot.png'))).toBe(true);
                expect(form.requests).toEqual([]);
            });

            it('asks for the alternative text of the image that the user selects', async () => {
                await form.field(body, '<p>One</p><img src="/a.png" alt="a.png">');
                const box = await editor();
                await focus(box);
                await select(box.querySelector('img')!, true);
                await push('Alternative text');
                const popover = within(await get('dialog', 'Alternative text'));
                const text = popover.getByRole<HTMLInputElement>('textbox', { name: 'Alternative text' });
                expect(text.value).toBe('a.png');
                await type(text, 'A map of the venue');
                await click(popover.getByRole('button', { name: 'Apply' }));
                expect(await form.written()).toContain('<img src="/a.png" alt="A map of the venue">');
            });

            it('writes a caption below the image that the user selects, which stays one image to select', async () => {
                await form.field(body, '<p>One</p><img src="/a.png" alt="A map">');
                const box = await editor();
                await focus(box);
                await select(box.querySelector('img')!, true);
                await push('Caption');
                await typeAtEnd(box, 'The venue', 'figcaption');
                const figure = '<figure><img src="/a.png" alt="A map"><figcaption>The venue</figcaption></figure>';
                await waitFor(async () => expect(await form.written()).toContain(figure));
                await select(box.querySelector('img')!, true);
                await push('Alternative text');
                const popover = within(await get('dialog', 'Alternative text'));
                expect(popover.getByRole<HTMLInputElement>('textbox', { name: 'Alternative text' }).value).toBe(
                    'A map',
                );
            });

            const article = {
                ...body,
                toolbarButtons: [
                    ['bold', { label: 'Heading', tools: ['h2', 'h3'], textualButtons: true }],
                    ['textColor', 'table', 'details'],
                ] as Tools,
                textColors: [{ name: 'red', label: 'Red', color: '#dc2626', darkColor: '#f87171' }],
            };

            it('runs the tools of a dropdown, and colors the selected text from its menu', async () => {
                await form.field(article, '<p>Hello</p>');
                const box = await editor();
                expect(screen.queryByRole('button', { name: 'Heading 2' })).toBeNull();
                await pick('Heading', 'Heading 2', 'menuitemcheckbox');
                expect(await form.written()).toContain('<h2>Hello</h2>');
                await focus(box);
                await select(box.querySelector('h2')!);
                await pick('Text color', 'Red', 'menuitemradio');
                expect(await form.written()).toMatch(
                    /^<h2><span data-color="red" style="color: light-dark\(.+\);?">Hello<\/span><\/h2>/,
                );
            });

            it('inserts a table, none inside another, and a section that opens from a named toggle', async () => {
                await form.field(article);
                await editor();
                await push('Table');
                expect(await form.written()).toContain('<table');
                expect((await get('button', 'Table')).getAttribute('aria-disabled')).toBe('true');
                await push('Collapsible section');
                expect(await form.written()).toContain('<details>');
                const toggle = await get('button', 'Expand the section');
                expect(toggle.getAttribute('aria-expanded')).toBe('false');
            });

            const letter = {
                ...body,
                toolbarButtons: [['bold'], ['customBlocks', 'mergeTags']] as Tools,
                customBlocks: [{ id: 'quote', label: 'Quote' }],
                mentions: true,
                mergeTags: [{ name: 'first_name', label: 'First name' }],
            };
            const tag = '<span data-type="mergeTag" data-id="first_name">{{ First name }}</span>';

            it('inserts a merge tag from its menu, or typed after {{ until Escape', async () => {
                await form.field(letter, '<p>Hi</p>');
                await editor();
                await pick('Insert a merge tag', 'First name');
                expect(await form.written()).toContain(tag);
                await form.clear();

                await form.field(letter, '<p></p>');
                const box = await editor();
                await typeAtEnd(box, '{{fi');
                await get('option', 'First name');
                await press(box, 'Escape');
                await waitFor(() => expect(screen.queryByRole('option')).toBeNull());
                expect(await form.written()).toBe('<p>{{fi</p>');
                await form.clear();

                await form.field(letter, '<p></p>');
                await typeAtEnd(await editor(), '{{first_');
                await click(await get('option', 'First name'));
                expect(await form.written()).toContain(tag);
            });

            it('mentions a record that the server finds, chosen with Enter, in one paragraph', async () => {
                form.answers(() => [{ value: '7', label: 'Ann' }]);
                await form.field(letter, '<p>Hi</p>');
                const box = await editor();
                await typeAtEnd(box, ' @an');
                await get('option', 'Ann');
                await get('listbox', 'Suggestions');
                expect(form.requests.at(-1)!.url).toBe('/admin/posts/fields/title/mentions?record=1');
                await press(box, 'Enter');
                expect(await form.written()).toMatch(
                    /^<p>Hi <span data-type="mention" data-id="7" data-label="Ann"[^>]*>@Ann<\/span> <\/p>$/,
                );
            });

            it('shows a custom block as the server previews it, and inserts one through its form', async () => {
                form.answers(({ method }) =>
                    method === 'get'
                        ? { heading: 'Quote', form: { components: [], columns: null } }
                        : { config: { source: 'Ada' }, preview: '<aside>Ada</aside>' },
                );
                const config = '{&quot;source&quot;:&quot;Ada&quot;}';
                const block = `<div data-type="customBlock" data-id="quote" data-config="${config}"></div>`;
                await form.field(letter, block);
                expect((await find({ text: 'Ada' }))[0].tagName).toBe('ASIDE');
                await get('button', 'Edit the Quote');
                await pick('Insert a block', 'Quote');
                const dialog = within(await get('dialog', 'Quote'));
                await click(await dialog.findByRole('button', { name: 'Apply' }));
                await waitFor(async () => expect(String(await form.written()).split(block)).toHaveLength(3));
                const posted = form.requests.filter(({ method }) => method === 'post').map(({ url }) => url);
                expect(posted, 'the stored block shows as it is, and the added one goes through its form').toEqual([
                    '/admin/posts/fields/title/blocks/quote/preview?record=1',
                    '/admin/posts/fields/title/blocks/quote?record=1',
                ]);
            });
        });
    });
}
