// @vitest-environment jsdom
import type { FileDetails } from '@halogenhq/core';
import { router } from '@inertiajs/svelte';
import { screen, within } from '@testing-library/svelte';
import { fireEvent } from '@/test/events';
import { act, cleanup, draw } from '@/test/draw.svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { part } from '@/test/parts';
import FileEntryContent from '@/components/entries/file-entry.svelte';
import FileProps from '@/components/files/file-props.svelte';
import { RECORD_FILES } from '@/components/files/file-refresh';

const NOW = Date.UTC(2027, 0, 1);
const MINUTE = 60_000;
const at = (minutes: number) => NOW / 1000 + minutes * 60;

const photo: FileDetails = {
    name: 'doors.jpg',
    type: 'image/jpeg',
    viewer: 'image',
    size: 482_133,
    url: '/storage/doors.jpg?signature=a',
    downloadUrl: '/storage/doors.jpg?download&signature=a',
    expiresAt: at(30),
};
const deck: FileDetails = {
    ...photo,
    name: 'Shipping Rust.pdf',
    type: 'application/pdf',
    viewer: 'pdf',
    url: '/admin/uploads/pdf?file=a',
};
const page: FileDetails = { name: 'page.html', size: 10, downloadUrl: '/storage/page.html?download' };

const reload = vi.spyOn(router, 'reload');

function entry(files: FileDetails[], props: string[] | null = RECORD_FILES) {
    return part(FileProps, { value: props }, () => [
        part(FileEntryContent, { component: { name: 'files', label: 'Files' }, value: files }),
    ]);
}

async function open(name: string) {
    await fireEvent.click(screen.getByRole('button', { name: `Open ${name}` }));
    await act(() => vi.dynamicImportSettled());
    return screen.getByRole('dialog');
}

// Answers the reload in flight with `files`.
async function answer(files: FileDetails[], rerender: ReturnType<typeof draw>['rerender']) {
    await act(async () => {
        await rerender(() => entry(files));
        reload.mock.lastCall![0]!.onFinish!({} as never);
    });
}

beforeEach(() => {
    vi.useFakeTimers({ now: NOW, toFake: ['Date', 'setTimeout', 'clearTimeout'] });
    reload.mockReset().mockImplementation(() => {});
});
afterEach(() => {
    cleanup();
    vi.useRealTimers();
});

describe('the file viewer', () => {
    it('asks for an expired link before it shows the file, and keeps the shown one through a later refresh', async () => {
        const { rerender } = draw(() => entry([{ ...deck, expiresAt: at(-1) }]));
        const dialog = await open('Shipping Rust.pdf');
        expect(within(dialog).getByText('Loading the file…')).toBeTruthy();
        expect(dialog.querySelector('iframe')).toBeNull();
        await act(() => vi.advanceTimersByTimeAsync(0));
        expect(reload).toHaveBeenCalledTimes(1);
        expect(reload.mock.lastCall![0]).toMatchObject({ only: ['record'], preserveErrors: true });
        await answer([{ ...deck, url: '/admin/uploads/pdf?file=b', expiresAt: at(30) }], rerender);
        const frame = dialog.querySelector('iframe')!;
        expect(frame.getAttribute('src')).toBe('/admin/uploads/pdf?file=b');

        await act(() => vi.advanceTimersByTimeAsync(25 * MINUTE));
        expect(reload).toHaveBeenCalledTimes(2);
        await answer([{ ...deck, url: '/admin/uploads/pdf?file=c', expiresAt: at(55) }], rerender);
        expect(dialog.querySelector('iframe')).toBe(frame);
        expect(frame.getAttribute('src')).toBe('/admin/uploads/pdf?file=b');
        expect(within(dialog).getByRole('link', { name: 'Open in a tab' }).getAttribute('href')).toBe(
            '/admin/uploads/pdf?file=c',
        );
    });

    it('asks once more for a file that fails, and then says so', async () => {
        const { rerender } = draw(() => entry([photo]));
        const dialog = await open('doors.jpg');
        await fireEvent.error(within(dialog).getByAltText('doors.jpg'));
        await act(() => vi.advanceTimersByTimeAsync(0));
        expect(reload).toHaveBeenCalledTimes(1);
        await answer([{ ...photo, url: '/storage/doors.jpg?signature=b' }], rerender);
        const image = within(dialog).getByAltText('doors.jpg');
        expect(image.getAttribute('src')).toBe('/storage/doors.jpg?signature=b');
        await fireEvent.error(image);
        expect(within(dialog).getByRole('alert').textContent).toMatch(/couldn't be shown/);
        expect(reload).toHaveBeenCalledTimes(1);
    });

    it('says that a link expired where the page can ask for no other', async () => {
        draw(() => entry([{ ...deck, expiresAt: at(-1) }], null));
        const dialog = await open('Shipping Rust.pdf');
        expect(within(dialog).getByRole('alert').textContent).toMatch(/expired/);
        expect(dialog.querySelector('iframe')).toBeNull();
        expect(reload).not.toHaveBeenCalled();
    });

    it('downloads from the list with a new link once the old one expired', async () => {
        const expired = { ...page, expiresAt: at(-1) };
        const { rerender } = draw(() => entry([expired]));
        const clicked = vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(() => {});
        const link = screen.getByRole('link', { name: 'Download page.html' });
        const click = new MouseEvent('click', { bubbles: true, cancelable: true });
        await fireEvent(link, click);
        expect(click.defaultPrevented).toBe(true);
        await act(() => vi.advanceTimersByTimeAsync(0));
        await answer(
            [{ ...page, downloadUrl: '/storage/page.html?download&signature=b', expiresAt: at(30) }],
            rerender,
        );
        expect(clicked).toHaveBeenCalledTimes(1);
        expect(link.getAttribute('href')).toContain('signature=b');
        clicked.mockRestore();
    });
});
