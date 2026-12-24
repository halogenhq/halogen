// @vitest-environment jsdom
import type { ActivityEntry } from '@halogenhq/core';
import { router } from '@inertiajs/svelte';
import { fireEvent, screen } from '@testing-library/svelte';
import { cleanup, render } from '@/test/draw.svelte';
import { part } from '@/test/parts';
import { afterEach, expect, it, vi } from 'vitest';
import { ActivityChanges } from '@/components/activity-timeline';
import RestoreDialog from '@/components/activity/restore-dialog.svelte';

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

const url = '/admin/posts/5/activity/01K7XRWX0E4CMFRGZ8F5T0XFJN/restore';
const entry = {
    id: '01K7XRWX0E4CMFRGZ8F5T0XFJN',
    event: 'updated',
    kind: 'updated',
    label: 'Updated',
    createdAt: '2026-12-20T09:00:00Z',
    restoreUrl: url,
    changes: [
        { field: 'title', label: 'Title', old: 'TypeScript 6 in practice', new: 'TS6!!', restorable: true },
        { field: 'excerpt', label: 'Excerpt', old: 'What changed.', new: 'lol', restorable: true },
        { field: 'tags', label: 'Tags', old: ['1'], new: ['2'] },
    ],
} as ActivityEntry;

it('offers Restore on each change that the viewer may restore', async () => {
    const restore = vi.fn();
    await render(() => part(ActivityChanges, { changes: entry.changes, canRestore: true, onRestore: restore }));
    expect(screen.queryByRole('button', { name: 'Restore Tags' })).toBeNull();
    await fireEvent.click(screen.getByRole('button', { name: 'Restore Excerpt' }));
    expect(restore).toHaveBeenCalledExactlyOnceWith('excerpt');
});

it('chooses the earlier values, and restores those the user keeps chosen at the version that the preview read', async () => {
    const post = vi.spyOn(router, 'post').mockImplementation(() => {});
    const preview = {
        changes: [
            { field: 'title', label: 'Title', old: 'TS6!!', new: 'TypeScript 6 in practice' },
            { field: 'excerpt', label: 'Excerpt', old: 'lol', new: 'What changed.' },
        ],
        version: 4,
    };
    await render(() => part(RestoreDialog, { entry, preview, onClose: () => {} }));
    expect(await screen.findByRole('alertdialog', { name: 'Restore earlier values' })).toBeTruthy();
    const earlier = screen.getAllByRole('radio', { name: 'Restore earlier' });
    expect(earlier.map((radio) => radio.getAttribute('aria-checked'))).toEqual(['true', 'true']);
    await fireEvent.click(screen.getAllByRole('radio', { name: 'Keep current' })[1]);
    await fireEvent.click(screen.getByRole('button', { name: 'Restore' }));
    expect(post).toHaveBeenCalledExactlyOnceWith(url, { fields: ['title'], version: 4 }, expect.anything());
});

it("shows a field's refusal under it", async () => {
    vi.spyOn(router, 'post').mockImplementation((_url, _data, options) =>
        options?.onError?.({ title: "You can't change Title" }),
    );
    const preview = { changes: [{ field: 'title', label: 'Title', old: 'TS6!!', new: 'TypeScript 6 in practice' }] };
    await render(() => part(RestoreDialog, { entry, preview, onClose: () => {} }));
    await fireEvent.click(await screen.findByRole('button', { name: 'Restore' }));
    expect(await screen.findByText("You can't change Title")).toBeTruthy();
});
