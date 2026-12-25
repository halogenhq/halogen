// @vitest-environment jsdom
import type { Action } from '@halogenhq/core';
import { http } from '@inertiajs/vue3';
import { waitFor } from '@testing-library/vue';
import { h } from 'vue';
import { cleanup, render } from '@/test/draw';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { ActionModal } from '@/components/actions/action-modal';
import ViewModal from '@/components/actions/view-modal.vue';

// The modals' code never arrives.
vi.mock('@/components/actions/action-chunks', async (original) => {
    const never = () => new Promise(() => {});
    return {
        ...(await original<typeof import('@/components/actions/action-chunks')>()),
        chunks: { confirmation: never, form: never, view: never },
    };
});

const request = vi.fn(() => new Promise(() => {}));
const modal = { open: true, 'onUpdate:open': () => {}, finalFocus: () => null, onClosed: () => {} };

beforeEach(() => {
    vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    request.mockClear();
});

it("asks for its record's modal as it opens, before its code has loaded", async () => {
    const publish = { name: 'publish', label: 'Publish', requiresConfirmation: true, recordModal: true } as Action;
    await render(() =>
        h(ActionModal, {
            action: publish,
            name: 'publish',
            url: '/admin/posts/12/actions/publish',
            resourceUrl: '/admin/posts',
            slug: 'posts',
            options: { key: '12' },
            ...modal,
        }),
    );
    await waitFor(() =>
        expect(request).toHaveBeenCalledWith(expect.objectContaining({ url: '/admin/posts/12/action-modal' })),
    );
});

it('asks for the record that it views as it opens, before its code has loaded', async () => {
    await render(() => h(ViewModal, { resourceUrl: '/admin/posts', recordKey: '12', ...modal }));
    await waitFor(() =>
        expect(request).toHaveBeenCalledWith(expect.objectContaining({ url: '/admin/posts/12/record-view' })),
    );
});

// As Inertia tells of an address that it leaves for.
const location = (versionChange: boolean) => {
    const detail = { url: new URL('/exports/7', window.location.href), versionChange };
    document.dispatchEvent(new CustomEvent('inertia:location', { detail, cancelable: true }));
};

it("closes once its download leaves for the file, but not on a poll's answer from an updated server", async () => {
    const onClose = vi.fn();
    const download = { name: 'download', label: 'Download', requiresConfirmation: true } as Action;
    await render(() =>
        h(ActionModal, {
            action: download,
            name: 'download',
            url: '/admin/posts/actions/download',
            resourceUrl: '/admin/posts',
            slug: 'posts',
            options: {},
            ...modal,
            'onUpdate:open': onClose,
        }),
    );
    location(true);
    expect(onClose).not.toHaveBeenCalled();
    location(false);
    expect(onClose).toHaveBeenCalledExactlyOnceWith(false);
});
