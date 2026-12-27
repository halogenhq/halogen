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

    it('keeps the focus in the field as its files come and go', async () => {
        const { release } = serve();
        controlled(['a.pdf', 'b.pdf'], (props) =>
            part(FileUploadField, {
                component: { ...base, name: 'slides', multiple: true, maxFiles: 1 },
                target: { resource: 'meetups' },
                ...props,
            }),
        );
        const button = (name: string) => screen.getByRole('button', { name });
        for (const [removed, next] of [
            ['Remove a.pdf', 'Remove b.pdf'],
            ['Remove b.pdf', 'Title: browse'],
        ]) {
            button(removed).focus();
            await fireEvent.click(button(removed));
            await waitFor(() => expect(document.activeElement).toBe(button(next)));
        }
        await choose(pdf('deck.pdf'));
        await waitFor(() => expect(document.activeElement).toBe(button('Remove deck.pdf')));
        await release();
        await waitFor(() => expect(document.activeElement).toBe(button('Remove deck.pdf')));
    });

    it("moves a grid's file along its row by the arrow keys", async () => {
        const { onChange } = controlled(['a.pdf', 'b.pdf'], (props) =>
            part(FileUploadField, {
                component: { ...base, name: 'slides', multiple: true, reorderable: true, panelLayout: 'grid' },
                target: { resource: 'meetups' },
                ...props,
            }),
        );
        const handle = screen.getByRole('button', { name: 'Reorder a.pdf' });
        handle.focus();
        for (const key of [' ', 'ArrowRight', ' ']) await fireEvent.keyDown(document.activeElement!, { key });
        expect(onChange).toHaveBeenLastCalledWith(['b.pdf', 'a.pdf']);
    });

    it('keeps the focus on the button that moves a file, at the end of the list too', async () => {
        const { onChange } = controlled(['a.pdf', 'b.pdf'], (props) =>
            part(FileUploadField, {
                component: {
                    ...base,
                    name: 'slides',
                    multiple: true,
                    reorderable: true,
                    reorderableWithButtons: true,
                },
                target: { resource: 'meetups' },
                ...props,
            }),
        );
        for (const [name, order] of [
            ['Move a.pdf down', ['b.pdf', 'a.pdf']],
            ['Move a.pdf up', ['a.pdf', 'b.pdf']],
        ] as const) {
            const button = screen.getByRole('button', { name });
            button.focus();
            await fireEvent.click(button);
            expect(onChange).toHaveBeenLastCalledWith(order);
            await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('button', { name })));
            expect(button.getAttribute('aria-disabled')).toBe('true');
        }
    });

    it('takes no file without a target, as a form that has nothing to upload for', () => {
        controlled(['a.pdf'], (props) =>
            part(FileUploadField, { component: { ...base, name: 'gallery', multiple: true }, ...props }),
        );
        expect(screen.getByText('a.pdf')).toBeTruthy();
        expect(screen.queryByText('browse')).toBeNull();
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

    it('offers the accepted types in the picker', () => {
        expect(accepted(['application/pdf', 'csv', '.txt'], false)).toBe('application/pdf,.csv,.txt');
        expect(accepted([], true)).toBe('image/*');
        expect(accepted([], false)).toBeUndefined();
    });
});
