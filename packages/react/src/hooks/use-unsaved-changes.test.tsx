// @vitest-environment jsdom
import { followSession } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { cleanup, renderHook } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import translations from '@halogenhq/core/lang/en.json';
import { useUnsavedChanges } from '@/hooks/use-unsaved-changes';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(),
}));

const show = vi.fn();
let stop: () => void;

// The `401` that a poll gets once the session has ended.
function poll() {
    const response = { status: 401, data: { message: 'Unauthenticated.' }, headers: {} };
    document.dispatchEvent(new CustomEvent('inertia:httpException', { detail: { response }, cancelable: true }));
}

beforeEach(() => {
    // A panel without the prompts.
    vi.mocked(usePage).mockReturnValue({
        url: '/admin/posts/1/edit',
        props: { panel: { path: '/admin', locale: 'en' }, translations },
    } as unknown as ReturnType<typeof usePage>);
    vi.spyOn(router, 'visit').mockImplementation(() => {});
    stop = followSession({ show, dismiss: vi.fn() });
});

afterEach(() => {
    stop();
    cleanup();
    vi.restoreAllMocks();
    show.mockReset();
});

describe('useUnsavedChanges', () => {
    it('keeps the page of an ended session while the form holds unsaved values', () => {
        const { rerender, unmount } = renderHook((isDirty: boolean) => useUnsavedChanges(isDirty), {
            initialProps: false,
        });
        poll();
        expect(router.visit).toHaveBeenCalledTimes(1);

        rerender(true);
        poll();
        expect(show).toHaveBeenCalledOnce();
        expect(router.visit).toHaveBeenCalledTimes(1);

        rerender(false);
        poll();
        expect(router.visit).toHaveBeenCalledTimes(2);

        rerender(true);
        unmount();
        poll();
        expect(router.visit).toHaveBeenCalledTimes(3);
    });
});
