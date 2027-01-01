import type { Component } from '@halogenhq/core';
import type { HttpRequestConfig } from '@inertiajs/core';
import { fireEvent, screen, waitFor, within } from '@testing-library/dom';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { formPage } from './form-page';
import { chooseFiles, chooser, click, find, focus, get, inVietnamese, press, said, settle } from './harness';
import type { Mount } from './scene';

const upload = { component: 'FileUpload' };
const cover = { ...upload, image: true, maxSize: 1 };
const files = { ...upload, multiple: true };

const image = (name: string, size = 1) => new File(['x'.repeat(size)], name, { type: 'image/png' });
const pdf = (name: string) => new File(['pdf'], name, { type: 'application/pdf' });

export type UploadsOptions = {
    // Renders each case's scene.
    mount: Mount;
};

// Registers a Vitest test for each thing that a file field does with the files that a user gives it. The suite answers
// each upload through Inertia's HTTP client, reads the field's tokens as the form's save sends them, and fails as
// `runCorpus`'s do, on a console error or an axe violation.
export function runUploads({ mount }: UploadsOptions): void {
    describe('a file field', { timeout: 20_000 }, () => {
        const form = formPage(mount);

        // jsdom has no Blob URLs, which an uploaded image's preview takes.
        beforeEach(() => {
            vi.spyOn(URL, 'createObjectURL').mockReturnValue('blob:photo');
            vi.spyOn(URL, 'revokeObjectURL').mockImplementation(() => {});
        });
        afterEach(() => {
            vi.mocked(URL.createObjectURL).mockRestore();
            vi.mocked(URL.revokeObjectURL).mockRestore();
        });

        const sent = () => form.requests.filter(({ url }) => url.includes('/uploads'));
        const query = ({ url }: HttpRequestConfig) =>
            Object.fromEntries(new URL(url, location.href).searchParams.entries());
        const fileOf = ({ data }: HttpRequestConfig) => (data as FormData).get('file') as File;

        // Answers each upload with a token of its file's name.
        const serve = () => form.answers((request) => ({ token: `t-${fileOf(request).name}` }));

        // Answers one waiting upload at a time.
        function hold() {
            const waiting: (() => void)[] = [];
            form.answers(
                (request) =>
                    new Promise((resolve) => waiting.push(() => resolve({ token: `t-${fileOf(request).name}` }))),
            );
            return async () => {
                waiting.shift()?.();
                await settle();
            };
        }

        it('uploads a chosen file for its target and writes its token, which one file fills', async () => {
            const release = hold();
            await form.field(cover);
            expect((await chooser()).accept).toBe('image/*');
            await chooseFiles(image('cover.png'));
            await get('progressbar', 'Uploading cover.png');
            expect(sent().map(query)).toEqual([{ resource: 'posts', record: '1', field: 'title' }]);
            expect(fileOf(sent()[0]).name).toBe('cover.png');
            await click(await get('button', 'Save changes'));
            expect(form.visits, 'the save waits for the upload').toEqual([]);
            await release();
            await find({ text: 'cover.png' });
            expect(screen.queryByText('browse')).toBeNull();
            await find({ text: 'Replace' });
            await form.audit();
            expect(await form.written()).toBe('t-cover.png');
            await click(await get('button', 'Remove cover.png'));
            expect(await form.written()).toBeNull();
        });

        it("names a repeater item's field by its path", async () => {
            serve();
            const slides = { ...files, name: 'slides', label: 'Slides', required: false };
            const sessions = { component: 'Repeater', default: [], columns: {}, children: [slides] };
            await form.field(sessions, [{ slides: [] }]);
            await chooseFiles(pdf('deck.pdf'));
            await find({ text: 'deck.pdf' });
            expect(sent().map((request) => query(request).field)).toEqual(['title.slides']);
            expect(await form.written()).toEqual([{ slides: ['t-deck.pdf'] }]);
        });

        it("names the action whose modal holds the field, and the field by its path in the modal's form", async () => {
            serve();
            const slides = { ...files, name: 'slides', label: 'Slides', required: false };
            const sessions = {
                component: 'Repeater',
                name: 'sessions',
                label: 'Sessions',
                required: false,
                default: [],
                defaultItems: 1,
                columns: {},
                children: [slides],
            };
            await form.show([], {
                record: {},
                headerActions: [
                    {
                        name: 'upload-slides',
                        label: 'Upload slides',
                        requiresConfirmation: false,
                        schema: [sessions] as unknown as Component[],
                    },
                ],
            });
            await click(await get('button', 'Upload slides'));
            await get('dialog', /^Upload slides/);
            await chooseFiles(pdf('deck.pdf'));
            await find({ text: 'deck.pdf' });
            expect(sent().map(query)).toEqual([
                { resource: 'posts', record: '1', action: 'upload-slides', field: 'sessions.slides' },
            ]);
        });

        describe('in a list, whose items move and go while it uploads', () => {
            const speakers = {
                component: 'Repeater',
                default: [],
                columns: {},
                itemLabel: 'name',
                children: [
                    { component: 'TextInput', name: 'name', label: 'Name', required: false },
                    { ...upload, name: 'photo', label: 'Photo', required: false },
                ],
            };
            const [ada, grace] = [
                { name: 'Ada', photo: null },
                { name: 'Grace', photo: null },
            ];
            const uploading = async (name: string) => {
                const release = hold();
                await form.field(speakers, [ada, grace]);
                const item = await get('group', name);
                await waitFor(() => expect(item.querySelector('input[type="file"]')).toBeTruthy());
                const file = image('photo.png');
                fireEvent.change(item.querySelector('input[type="file"]')!, { target: { files: [file] } });
                await within(item).findByRole('progressbar', { name: 'Uploading photo.png' });
                await waitFor(() => expect(sent()).toHaveLength(1));
                return release;
            };

            it('gives the file to the item that it was chosen for, wherever that is by then', async () => {
                const release = await uploading('Grace');
                await click(await get('button', 'Move Grace up'));
                const item = within(await get('group', 'Grace'));
                await item.findByRole('progressbar', { name: 'Uploading photo.png' });
                await release();
                await item.findByText('photo.png');
                expect(await form.written()).toEqual([{ ...grace, photo: 't-photo.png' }, ada]);
            });

            it('stops the upload of an item that is deleted, and gives its file to no other', async () => {
                const release = await uploading('Ada');
                await click(await get('button', 'Delete Ada'));
                await waitFor(() => expect(screen.queryByRole('group', { name: 'Ada' })).toBeNull());
                expect(sent()[0].signal?.aborted).toBe(true);
                expect(screen.queryByRole('progressbar')).toBeNull();
                await release();
                expect(await form.written()).toEqual([grace]);
            });
        });

        it('goes on uploading while another step of a wizard shows, and shows its files on the way back', async () => {
            const release = hold();
            const slides = {
                ...files,
                name: 'slides',
                label: 'Slides',
                required: false,
                appendFiles: true,
                maxSize: 1,
                maxFiles: 3,
            };
            const body = { component: 'TextInput', name: 'body', label: 'Body', required: false };
            const steps = [
                { component: 'Step', key: 'files', label: 'Files', children: [slides] },
                { component: 'Step', key: 'text', label: 'Text', children: [body] },
            ];
            await form.show([{ component: 'Wizard', children: steps }]);
            await chooseFiles(pdf('a.pdf'), pdf('b.pdf'), image('large.png', 4096));
            await waitFor(() => expect(sent()).toHaveLength(2));
            await click(await get('button', 'Next'));
            await get('textbox', 'Body');
            await release();
            await click(await get('button', 'Back'));
            await find({ text: 'a.pdf' });
            await get('progressbar', 'Uploading b.pdf');
            await find({ text: 'The file is over 1 kB. Choose a smaller one.' });
            await chooseFiles(pdf('c.pdf'));
            await waitFor(() => expect(sent()).toHaveLength(3));
            await release();
            await release();
            await click(await get('button', 'Next'));
            await get('textbox', 'Body');
            expect((await form.saved()).slides).toEqual(['t-a.pdf', 't-b.pdf', 't-c.pdf']);
        });

        it('shows the stored file from its URL', async () => {
            const fileUrls = { title: { 'covers/a.png': 'https://cdn.test/a.png' } };
            await form.field(cover, 'covers/a.png', { props: { fileUrls } });
            await find({ text: 'a.png' });
            expect(document.querySelector('img')?.getAttribute('src')).toBe('https://cdn.test/a.png');
        });

        it('keeps a file outside its sizes, or of another type, from uploading, and says why', async () => {
            await form.field({ ...cover, minSize: 1, maxSize: 2 });
            await chooseFiles(image('large.png', 4096));
            await find({ text: 'The file is over 2 kB. Choose a smaller one.' });
            await click(await get('button', 'Remove large.png'));
            await chooseFiles(image('small.png'));
            await find({ text: 'The file is smaller than 1 kB' });
            expect(sent()).toEqual([]);
            await form.clear();

            serve();
            await form.field({ ...files, acceptedFileTypes: ['application/pdf', 'csv'] }, []);
            expect((await chooser()).accept).toBe('application/pdf,.csv');
            await chooseFiles(new File(['txt'], 'notes.txt', { type: 'text/plain' }), pdf('deck.pdf'));
            await find({ text: "Can't use notes.txt. Choose another type of file." });
            await waitFor(() => expect(sent().map((request) => fileOf(request).name)).toEqual(['deck.pdf']));
        });

        it('drops the file that a single file field refused once another takes its place', async () => {
            serve();
            await form.field(cover);
            await chooseFiles(image('large.png', 4096));
            const refused = 'The file is over 1 kB. Choose a smaller one.';
            await find({ text: refused });
            await chooseFiles(image('new.png'));
            await find({ text: 'new.png' });
            expect(screen.queryByText('large.png')).toBeNull();
            expect(screen.queryByText(refused)).toBeNull();
            expect(await form.written()).toBe('t-new.png');
        });

        it('moves and removes the files of a list, and shows them without buttons when read-only', async () => {
            const gallery = { ...files, reorderable: true };
            await form.field({ ...gallery, withoutReorderingButtons: true }, ['a.pdf', 'b.pdf']);
            const handle = await get('button', 'Reorder b.pdf');
            expect(screen.queryByRole('button', { name: 'Move b.pdf up' })).toBeNull();
            for (const key of ['Enter', 'ArrowUp', 'Enter']) await press(handle, key);
            expect(await form.written()).toEqual(['b.pdf', 'a.pdf']);
            await click(await get('button', 'Remove a.pdf'));
            expect(await form.written()).toEqual(['b.pdf']);
            await form.clear();

            await form.field(gallery, ['a.pdf', 'b.pdf']);
            await click(await get('button', 'Move b.pdf up'));
            expect(await form.written()).toEqual(['b.pdf', 'a.pdf']);
            await form.clear();

            await form.field({ ...gallery, panelLayout: 'grid' }, ['a.pdf', 'b.pdf']);
            await click(await get('button', 'Move b.pdf back'));
            expect(await form.written()).toEqual(['b.pdf', 'a.pdf']);
            await form.clear();

            await form.field({ ...gallery, readOnly: true }, ['a.pdf']);
            await find({ text: 'a.pdf' });
            expect(screen.queryByRole('button', { name: /a\.pdf/ })).toBeNull();
            expect(screen.queryByText('browse')).toBeNull();
        });

        it('keeps the focus on the button that moves a file, and moves one along the row of a grid', async () => {
            const gallery = { ...files, reorderable: true };
            await form.field(gallery, ['a.pdf', 'b.pdf']);
            for (const [name, order] of [
                ['Move a.pdf down', ['b.pdf', 'a.pdf']],
                ['Move a.pdf up', ['a.pdf', 'b.pdf']],
            ] as const) {
                await focus(await get('button', name));
                await click(document.activeElement!);
                expect(await form.written()).toEqual(order);
                const button = await get('button', name);
                await waitFor(() => expect(document.activeElement).toBe(button));
                expect(button.getAttribute('aria-disabled'), 'at the end of the list').toBe('true');
            }
            await form.clear();

            await form.field({ ...gallery, panelLayout: 'grid' }, ['a.pdf', 'b.pdf']);
            await focus(await get('button', 'Reorder a.pdf'));
            for (const key of [' ', 'ArrowRight', ' ']) await press(document.activeElement!, key);
            expect(await form.written()).toEqual(['b.pdf', 'a.pdf']);
        });

        it('keeps the focus in the field as its files come and go', async () => {
            const release = hold();
            await form.field({ ...files, maxFiles: 1 }, ['a.pdf', 'b.pdf']);
            const isFocused = (name: string | RegExp) =>
                waitFor(() => expect(document.activeElement).toBe(screen.getByRole('button', { name })));
            for (const [removed, next] of [
                ['Remove a.pdf', 'Remove b.pdf'],
                ['Remove b.pdf', 'Title: browse'],
            ]) {
                await focus(await get('button', removed));
                await click(document.activeElement!);
                await isFocused(next);
            }
            await chooseFiles(pdf('deck.pdf'));
            await isFocused('Remove deck.pdf');
            await release();
            await isFocused('Remove deck.pdf');
        });

        it('adds new files at the start of a list, or at its end with appendFiles', async () => {
            serve();
            for (const [field, order] of [
                [files, ['t-b.pdf', 'a.pdf']],
                [{ ...files, appendFiles: true }, ['a.pdf', 't-b.pdf']],
            ] as const) {
                await form.field(field, ['a.pdf']);
                await chooseFiles(pdf('b.pdf'));
                await find({ text: 'b.pdf' });
                expect(await form.written()).toEqual(order);
                await form.clear();
            }
        });

        it('says how few files it takes, takes no more than its most, and uploads so many at once', async () => {
            const release = hold();
            await form.field({ ...files, minFiles: 2, maxFiles: 3, maxParallelUploads: 1 }, ['a.pdf']);
            const [least] = await find({ text: 'At least 2 files' });
            expect(said(least.parentElement)).toContain('up to 3 files');
            await chooseFiles(pdf('b.pdf'), pdf('c.pdf'), pdf('d.pdf'));
            expect(screen.queryByText('d.pdf')).toBeNull();
            expect(sent()).toHaveLength(1);
            // The list is full, so the drop zone is gone while the two upload.
            expect(screen.queryByText('browse')).toBeNull();
            await release();
            await waitFor(() => expect(sent()).toHaveLength(2));
            await release();
            expect(await form.written()).toEqual(['t-c.pdf', 't-b.pdf', 'a.pdf']);
        });

        it('uploads a pasted file unless withoutPasting', async () => {
            // jsdom has no ClipboardEvent, which File Input takes a paste as.
            vi.stubGlobal('ClipboardEvent', class extends Event {});
            serve();
            const paste = async (field: object) => {
                await form.field({ ...files, ...field }, []);
                const [zone] = await find({ text: 'browse' });
                fireEvent.paste(zone, {
                    clipboardData: {
                        files: [pdf('pasted.pdf')],
                        items: [{ kind: 'file', type: 'application/pdf', getAsFile: () => pdf('pasted.pdf') }],
                        types: ['Files'],
                        getData: () => '',
                    },
                });
                await settle();
                await form.clear();
                return sent().length;
            };
            expect(await paste({})).toBe(1);
            expect(await paste({ withoutPasting: true })).toBe(1);
            vi.unstubAllGlobals();
        });

        it("replaces the file that it holds through a Replace button whose name starts with the field's label", async () => {
            const release = hold();
            await form.field(cover, 'covers/old.png');
            expect(said(await get('button', 'Title: Replace'))).toBe('Replace');
            await chooseFiles(image('new.png'));
            await waitFor(() => expect(sent()).toHaveLength(1));
            // While the new file uploads, the zone takes no other.
            expect(screen.queryByText('Replace')).toBeNull();
            await release();
            await find({ text: 'Replace' });
            expect(await form.written()).toBe('t-new.png');
        });

        it('says on one line the largest size, the bounds and the shape of an image before one is chosen', async () => {
            await form.field({
                ...cover,
                maxSize: 2048,
                imageDimensions: { minWidth: 640 },
                imageAspectRatio: { width: 16, height: 9 },
            });
            const [size] = await find({ text: 'Up to 2 MB' });
            expect(said(size.closest('p'))).toBe('Up to 2 MB · 16:9 · at least 640 px wide');
        });

        it('downloads stored files under their names, opens those with a viewer, and has no remove button', async () => {
            const slides = { downloadable: true, openable: true, withoutDeleting: true };
            const deck = 'slides/x1.pdf';
            const notes = 'slides/notes.html';
            const downloadUrl = '/storage/slides/x1.pdf?signature=d0';
            const viewer = { type: 'application/pdf', viewer: 'pdf' as const, url: '/admin/uploads/pdf?file=a' };
            const names = { [deck]: 'Async Rust.pdf', [notes]: 'notes.html' };
            const field = { ...files, ...slides, name: 'title', label: 'Title', required: false };
            await form.show(
                [
                    { ...field, fileNamesField: 'names' },
                    { component: 'Hidden', name: 'names' },
                ],
                {
                    record: { title: [deck, notes], names },
                    props: {
                        downloadUrls: { title: { [deck]: downloadUrl } },
                        fileDetails: {
                            title: {
                                [deck]: { name: 'Async Rust.pdf', ...viewer, downloadUrl },
                                [notes]: { name: 'notes.html', downloadUrl: '/storage/slides/notes.html?download' },
                            },
                        },
                    },
                },
            );
            const download = await get<HTMLAnchorElement>('link', 'Download Async Rust.pdf');
            expect([download.getAttribute('href'), download.download]).toEqual([downloadUrl, 'Async Rust.pdf']);
            await get('link', 'Download notes.html');
            expect(screen.queryByRole('button', { name: 'Open notes.html' })).toBeNull();
            expect(screen.queryByRole('button', { name: 'Remove Async Rust.pdf' })).toBeNull();
            await click(await get('button', 'Open Async Rust.pdf'));
            const dialog = await get('dialog');
            expect((await within(dialog).findByTitle('Async Rust.pdf')).tagName).toBe('IFRAME');
        });

        it('opens the image editor for an image, and skipping it uploads nothing', async () => {
            await form.field({ ...upload, image: true, imageEditor: true, avatar: true });
            await chooseFiles(image('me.png'));
            const dialog = await get('dialog', 'Crop me.png');
            expect(dialog.querySelector('img')?.getAttribute('src')).toBe('blob:photo');
            expect(screen.getByText('Cropping me.png').getAttribute('role')).toBe('status');
            await click(await get('button', "Don't upload"));
            await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
            await find({ text: 'browse' });
            expect(sent()).toEqual([]);
        });

        it("reads the crop out in the panel's language", async () => {
            await form.field({ ...upload, image: true, imageEditor: true }, undefined, {
                props: { page: inVietnamese },
            });
            await chooseFiles(image('me.png'));
            const dialog = await get('dialog');
            const photo = dialog.querySelector('img')!;
            Object.defineProperties(photo, { naturalWidth: { value: 400 }, naturalHeight: { value: 300 } });
            fireEvent.load(photo);
            const read = (name: string) => {
                const part = within(dialog).getByLabelText(name);
                return ['aria-roledescription', 'aria-valuetext'].map((attribute) => part.getAttribute(attribute));
            };
            // It starts at four fifths of the image, in its middle.
            await waitFor(() =>
                expect(read('Vùng cắt')).toEqual([
                    'vùng cắt',
                    'rộng 320 và cao 240 điểm ảnh, cách trái 40 và cách trên 30',
                ]),
            );
            expect(read('Góc dưới bên phải')).toEqual(['tay kéo đổi cỡ', 'rộng 320 và cao 240 điểm ảnh']);
            fireEvent.keyDown(within(dialog).getByLabelText('Vùng cắt'), { key: 'ArrowRight' });
            await waitFor(() =>
                expect(read('Vùng cắt')[1]).toBe('rộng 320 và cao 240 điểm ảnh, cách trái 41 và cách trên 30'),
            );
        });
    });
}
