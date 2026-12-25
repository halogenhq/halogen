// @vitest-environment jsdom
import { http } from '@inertiajs/svelte';
import { screen, waitFor } from '@testing-library/svelte';
import { fireEvent } from '@/test/events';
import { act, cleanup } from '@/test/draw.svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { part } from '@/test/parts';
import { accepted } from '@/components/fields/file-drop-zone.svelte';
import { FileUploadField as BareFileUploadField } from '@/components/fields/file-upload';
import { base, controlled, framed } from '@/test/fields';

const FileUploadField = framed(BareFileUploadField);

afterEach(cleanup);

describe('FileUploadField', () => {
    const cover = { ...base, name: 'cover', label: 'Cover', image: true, maxSize: 1 };
    const posts = { resource: 'posts', record: '7' };

    // jsdom has no Blob URLs, which an uploaded image's preview takes.
    beforeEach(() => {
        vi.spyOn(URL, 'createObjectURL').mockReturnValue('blob:photo');
        vi.spyOn(URL, 'revokeObjectURL').mockImplementation(() => {});
    });

    // Answers each upload with the token of its file's name, once `release` lets it through.
    function serve() {
        const waiting: (() => void)[] = [];
        const request = vi.fn(
            ({ data }: { url: string; data: FormData }) =>
                new Promise((resolve) => {
                    const file = data.get('file') as File;
                    waiting.push(() => resolve({ status: 200, data: `{"token":"t-${file.name}"}`, headers: {} }));
                }),
        );
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        return { request, release: () => act(async () => waiting.shift()?.()) };
    }

    async function choose(...files: File[]) {
        await fireEvent.change(document.querySelector('input[type=file]')!, { target: { files } });
    }

    const pdf = (name: string) => new File(['pdf'], name, { type: 'application/pdf' });

    it('uploads a chosen file for its target and writes its token, which the form waits for', async () => {
        const request = vi.fn().mockResolvedValue({ status: 200, data: '{"token":"tok"}', headers: {} });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const end = vi.fn();
        const trackUpload = vi.fn(() => end);
        const { onChange } = controlled(null, (props) =>
            part(FileUploadField, { component: cover, target: posts, trackUpload, ...props }),
        );
        const file = new File(['png'], 'cover.png', { type: 'image/png' });
        expect(document.querySelector<HTMLInputElement>('input[type=file]')!.accept).toBe('image/*');
        await choose(file);
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith('tok'));
        const sent = request.mock.calls[0][0] as { url: string; data: FormData };
        expect(sent.url.endsWith('/uploads?resource=posts&record=7&field=cover')).toBe(true);
        expect(Object.fromEntries(sent.data.entries())).toEqual({ file });
        expect(trackUpload).toHaveBeenCalledTimes(1);
        expect(end).toHaveBeenCalledTimes(1);
        expect(screen.getByText('cover.png')).toBeTruthy();
        // One file fills the field: the next replaces it.
        expect(screen.queryByText('browse')).toBeNull();
        expect(screen.getByText('Replace').tagName).toBe('BUTTON');
        await fireEvent.click(screen.getByRole('button', { name: 'Remove cover.png' }));
        expect(onChange).toHaveBeenLastCalledWith(null);
    });

    it("names a repeater item's field by its path, and an action's modal by the action", async () => {
        const { request, release } = serve();
        controlled([], (props) =>
            part(FileUploadField, {
                component: { ...base, name: 'slides', multiple: true },
                target: { resource: 'meetups', record: '3', action: 'upload-slides' },
                path: 'sessions.slides',
                ...props,
            }),
        );
        await choose(pdf('deck.pdf'));
        await waitFor(() => expect(request).toHaveBeenCalledTimes(1));
        await release();
        const sent = new URL(request.mock.calls[0][0].url, 'https://forge.test');
        expect([sent.searchParams.get('action'), sent.searchParams.get('field')]).toEqual([
            'upload-slides',
            'sessions.slides',
        ]);
    });

    it('shows the stored file from its URL, and keeps a file outside its sizes from uploading', async () => {
        const request = vi.fn();
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const { set } = controlled('covers/a.png', (props) =>
            part(FileUploadField, {
                component: { ...cover, minSize: 1, maxSize: 2 },
                target: posts,
                urls: { 'covers/a.png': 'https://cdn.test/a.png' },
                ...props,
            }),
        );
        expect(screen.getByText('a.png')).toBeTruthy();
        expect(document.querySelector('img')?.getAttribute('src')).toBe('https://cdn.test/a.png');
        await set(null);
        await choose(new File(['x'.repeat(4096)], 'large.png', { type: 'image/png' }));
        expect((await screen.findByRole('alert')).textContent).toBe('The file is over 2 kB. Choose a smaller one.');
        await fireEvent.click(screen.getByRole('button', { name: 'Remove large.png' }));
        await choose(new File(['x'], 'small.png', { type: 'image/png' }));
        expect((await screen.findByRole('alert')).textContent).toBe('The file is smaller than 1 kB');
        expect(request).not.toHaveBeenCalled();
    });

    it('reorders and removes the files of a list, and shows them without buttons when read-only', async () => {
        const gallery = { ...base, name: 'gallery', multiple: true, reorderable: true };
        const { onChange } = controlled(['a.pdf', 'b.pdf'], (props) =>
            part(FileUploadField, { component: gallery, target: posts, ...props }),
        );
        expect(screen.queryByRole('button', { name: 'Move b.pdf up' })).toBeNull();
        const handle = screen.getByRole('button', { name: 'Reorder b.pdf' });
        await fireEvent.keyDown(handle, { key: 'Enter' });
        await fireEvent.keyDown(handle, { key: 'ArrowUp' });
        await fireEvent.keyDown(handle, { key: 'Enter' });
        expect(onChange).toHaveBeenLastCalledWith(['b.pdf', 'a.pdf']);
        await fireEvent.click(screen.getByRole('button', { name: 'Remove a.pdf' }));
        expect(onChange).toHaveBeenLastCalledWith(['b.pdf']);
        cleanup();
        controlled(['a.pdf'], (props) =>
            part(FileUploadField, { component: { ...gallery, readOnly: true }, target: posts, ...props }),
        );
        expect(screen.getByText('a.pdf')).toBeTruthy();
        expect(screen.queryAllByRole('button')).toEqual([]);
    });

    it('moves a file with buttons too, with reorderableWithButtons', async () => {
        const gallery = { ...base, name: 'gallery', multiple: true, reorderable: true, reorderableWithButtons: true };
        const { onChange } = controlled(['a.pdf', 'b.pdf'], (props) =>
            part(FileUploadField, { component: gallery, target: posts, ...props }),
        );
        expect(screen.getByRole('button', { name: 'Reorder b.pdf' })).toBeTruthy();
        await fireEvent.click(screen.getByRole('button', { name: 'Move b.pdf up' }));
        expect(onChange).toHaveBeenLastCalledWith(['b.pdf', 'a.pdf']);
    });

    it('takes no file without a target, as a form that has nothing to upload for', () => {
        controlled(['a.pdf'], (props) =>
            part(FileUploadField, { component: { ...base, name: 'gallery', multiple: true }, ...props }),
        );
        expect(screen.getByText('a.pdf')).toBeTruthy();
        expect(screen.queryByText('browse')).toBeNull();
    });

    it('adds new files at the start of a list, or at its end with appendFiles', async () => {
        const { release } = serve();
        const photos = { ...base, name: 'photos', multiple: true };
        const first = controlled(['a.pdf'], (props) =>
            part(FileUploadField, { component: photos, target: posts, ...props }),
        );
        await choose(pdf('b.pdf'));
        await waitFor(() => expect(screen.getByRole('progressbar', { name: 'Uploading b.pdf' })).toBeTruthy());
        await release();
        await waitFor(() => expect(first.onChange).toHaveBeenLastCalledWith(['t-b.pdf', 'a.pdf']));
        cleanup();
        const second = controlled(['a.pdf'], (props) =>
            part(FileUploadField, { component: { ...photos, appendFiles: true }, target: posts, ...props }),
        );
        await choose(pdf('c.pdf'));
        await waitFor(() => expect(screen.getByRole('progressbar', { name: 'Uploading c.pdf' })).toBeTruthy());
        await release();
        await waitFor(() => expect(second.onChange).toHaveBeenLastCalledWith(['a.pdf', 't-c.pdf']));
    });

    it('says how few files it takes, takes no more than maxFiles, and uploads maxParallelUploads of them at once', async () => {
        const { request, release } = serve();
        const decks = { ...base, name: 'decks', multiple: true, minFiles: 2, maxFiles: 3, maxParallelUploads: 1 };
        const { onChange } = controlled(['a.pdf'], (props) =>
            part(FileUploadField, { component: decks, target: posts, ...props }),
        );
        expect(screen.getByText('At least 2 files').parentElement!.textContent).toContain('up to 3 files');
        await choose(pdf('b.pdf'), pdf('c.pdf'), pdf('d.pdf'));
        expect(screen.queryByText('d.pdf')).toBeNull();
        await waitFor(() => expect(request).toHaveBeenCalledTimes(1));
        // The list is full, so the drop zone is gone while the two upload.
        expect(screen.queryByText('browse')).toBeNull();
        await release();
        await waitFor(() => expect(request).toHaveBeenCalledTimes(2));
        await release();
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith(['t-c.pdf', 't-b.pdf', 'a.pdf']));
    });

    it('uploads a pasted file unless withoutPasting', async () => {
        // jsdom has no ClipboardEvent, which File Input takes a paste as.
        vi.stubGlobal('ClipboardEvent', class extends Event {});
        const { request, release } = serve();
        const decks = { ...base, name: 'decks', multiple: true };
        const paste = () =>
            fireEvent.paste(screen.getByText('browse'), {
                clipboardData: {
                    files: [pdf('pasted.pdf')],
                    items: [{ kind: 'file', type: 'application/pdf', getAsFile: () => pdf('pasted.pdf') }],
                    types: ['Files'],
                    getData: () => '',
                },
            });
        controlled([], (props) => part(FileUploadField, { component: decks, target: posts, ...props }));
        await paste();
        await waitFor(() => expect(request).toHaveBeenCalledTimes(1));
        await release();
        cleanup();
        controlled([], (props) =>
            part(FileUploadField, { component: { ...decks, withoutPasting: true }, target: posts, ...props }),
        );
        await paste();
        expect(screen.queryByRole('progressbar')).toBeNull();
        expect(request).toHaveBeenCalledTimes(1);
        vi.unstubAllGlobals();
    });

    it("replaces a single file that the field holds, through a Replace button that the field's label names", async () => {
        const { request, release } = serve();
        const { onChange } = controlled('covers/old.png', (props) =>
            part(FileUploadField, { component: cover, target: posts, ...props }),
        );
        const replace = screen.getByText('Replace');
        expect(replace.id).toBe('title');
        // P72: a control at the coarse pointer's height on the card, its label in the foreground over the zone's muted
        // hint, where it read as disabled.
        // The label names the button, so a press on it opens the picker.
        expect(screen.getByRole('button', { name: 'Cover' })).toBe(replace);
        await choose(new File(['png'], 'new.png', { type: 'image/png' }));
        await waitFor(() => expect(request).toHaveBeenCalledTimes(1));
        // While the new file uploads, the zone takes no other.
        expect(screen.queryByText('Replace')).toBeNull();
        await release();
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith('t-new.png'));
        expect(screen.getByText('Replace')).toBeTruthy();
    });

    it('drops the file that a single file field refused once another takes its place', async () => {
        const { request, release } = serve();
        const { onChange } = controlled(null, (props) =>
            part(FileUploadField, { component: cover, target: posts, ...props }),
        );
        await choose(new File(['x'.repeat(4096)], 'large.png', { type: 'image/png' }));
        expect((await screen.findByRole('alert')).textContent).toBe('The file is over 1 kB. Choose a smaller one.');
        await choose(new File(['png'], 'new.png', { type: 'image/png' }));
        await waitFor(() => expect(request).toHaveBeenCalledTimes(1));
        expect(screen.queryByText('large.png')).toBeNull();
        expect(screen.queryByRole('alert')).toBeNull();
        await release();
        await waitFor(() => expect(onChange).toHaveBeenLastCalledWith('t-new.png'));
    });

    it("refuses a file of a type that the field doesn't take, and says which", async () => {
        const request = vi.fn();
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        controlled([], (props) =>
            part(FileUploadField, {
                component: { ...base, name: 'decks', multiple: true, acceptedFileTypes: ['application/pdf'] },
                target: posts,
                ...props,
            }),
        );
        await choose(new File(['txt'], 'notes.txt', { type: 'text/plain' }), pdf('deck.pdf'));
        expect((await screen.findByRole('alert')).textContent).toBe(
            "Can't use notes.txt. Choose another type of file.",
        );
        await waitFor(() => expect(request).toHaveBeenCalledTimes(1));
        expect((request.mock.calls[0][0] as { data: FormData }).data.get('file')).toMatchObject({ name: 'deck.pdf' });
    });

    it("says a single file's largest size, and the bounds and shape of an image, on one line before a file is chosen", () => {
        controlled(null, (props) =>
            part(FileUploadField, {
                component: {
                    ...cover,
                    maxSize: 2048,
                    imageDimensions: { minWidth: 640 },
                    imageAspectRatio: { width: 16, height: 9 },
                },
                target: posts,
                ...props,
            }),
        );
        expect(screen.getByText('Up to 2 MB').closest('p')!.textContent).toBe(
            'Up to 2 MB · 16:9 · at least 640 px wide',
        );
    });

    it('downloads stored files under their names, opens those with a viewer over the page, and has no remove button', async () => {
        const slides = {
            ...base,
            name: 'slides',
            multiple: true,
            downloadable: true,
            openable: true,
            withoutDeleting: true,
            fileNamesField: 'slide_names',
        };
        const downloadUrl = '/storage/slides/x1.pdf?signature=d0';
        controlled(['slides/x1.pdf', 'slides/notes.html'], (props) =>
            part(FileUploadField, {
                component: slides,
                target: posts,
                downloadUrls: { 'slides/x1.pdf': downloadUrl },
                details: {
                    'slides/x1.pdf': {
                        name: 'Async Rust.pdf',
                        type: 'application/pdf',
                        viewer: 'pdf',
                        url: '/admin/uploads/pdf?file=a',
                        downloadUrl,
                    },
                    'slides/notes.html': { name: 'notes.html', downloadUrl: '/storage/slides/notes.html?download' },
                },
                names: { 'slides/x1.pdf': 'Async Rust.pdf' },
                ...props,
            }),
        );
        const download = screen.getByRole('link', { name: 'Download Async Rust.pdf' });
        expect([download.getAttribute('href'), download.getAttribute('download')]).toEqual([
            '/storage/slides/x1.pdf?signature=d0',
            'Async Rust.pdf',
        ]);
        expect(screen.queryByRole('button', { name: 'Open notes.html' })).toBeNull();
        expect(screen.getByRole('link', { name: 'Download notes.html' })).toBeTruthy();
        await fireEvent.click(screen.getByRole('button', { name: 'Open Async Rust.pdf' }));
        await act(() => vi.dynamicImportSettled());
        expect(screen.getByRole('dialog').querySelector('iframe')?.title).toBe('Async Rust.pdf');
        expect(screen.queryByRole('button', { name: 'Remove Async Rust.pdf' })).toBeNull();
    });

    it("sets a held portrait's remove button on its corner, level with the drop zone beside it", () => {
        const avatar = { ...base, name: 'avatar', label: 'Avatar', image: true, avatar: true };
        controlled('avatars/me.png', (props) =>
            part(FileUploadField, {
                component: avatar,
                target: { page: 'profile' },
                urls: { 'avatars/me.png': '/storage/avatars/me.png' },
                ...props,
            }),
        );
        const tray = screen.getByRole('button', { name: 'Remove me.png' }).parentElement!;
        expect(tray.className.split(' ')).toEqual(expect.arrayContaining(['absolute', '-end-1', '-bottom-1']));
        // P72: on the page's grey, the tray read as a hole in the portrait beside the drop zone's Replace on the card.
        expect(tray.className.split(' ')).toEqual(
            expect.arrayContaining(['bg-card', 'in-data-halogen-modal:bg-popover', 'in-data-halogen-sheet:bg-popover']),
        );
        expect(tray.className.split(' ')).not.toContain('bg-background');
        const portrait = tray.closest('li')!;
        expect(portrait.className.split(' ')).toContain('relative');
        expect(portrait.closest('ul')!.parentElement!.className.split(' ')).toContain('items-center');
    });

    it('opens the image editor for an image, whose row holds its place, and skipping it uploads nothing', async () => {
        const { request } = serve();
        const avatar = { ...base, name: 'avatar', label: 'Avatar', image: true, imageEditor: true, avatar: true };
        controlled(null, (props) =>
            part(FileUploadField, { component: avatar, target: { page: 'profile' }, ...props }),
        );
        await choose(new File(['png'], 'me.png', { type: 'image/png' }));
        expect(screen.getByText('Cropping me.png').getAttribute('role')).toBe('status');
        const dialog = await screen.findByRole('dialog', { name: 'Crop me.png' });
        expect(dialog.querySelector('img')?.getAttribute('src')).toBe('blob:photo');
        await fireEvent.click(screen.getByRole('button', { name: "Don't upload" }));
        await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
        expect(screen.queryByText('Cropping me.png')).toBeNull();
        expect(screen.getByText('browse')).toBeTruthy();
        expect(request).not.toHaveBeenCalled();
    });

    it('offers the accepted types in the picker', () => {
        expect(accepted(['application/pdf', 'csv', '.txt'], false)).toBe('application/pdf,.csv,.txt');
        expect(accepted([], true)).toBe('image/*');
        expect(accepted([], false)).toBeUndefined();
    });
});
