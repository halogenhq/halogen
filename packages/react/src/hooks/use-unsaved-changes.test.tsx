// @vitest-environment jsdom
import { followSession, type Panel } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { cleanup, renderHook } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { useUnsavedChanges } from '@/hooks/use-unsaved-changes';
import { english } from '@/test/catalog';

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

function mockPanel(panel: Partial<Panel> = {}) {
    vi.mocked(usePage).mockReturnValue({
        url: '/admin/posts/1/edit',
        props: { panel: { path: '/admin', locale: 'en', catalogUrl: english, ...panel } },
    } as unknown as ReturnType<typeof usePage>);
}

beforeEach(() => {
    mockPanel();
    vi.spyOn(router, 'visit').mockImplementation(() => {});
    stop = followSession({ show, dismiss: vi.fn() });
});

afterEach(() => {
    stop();
    cleanup();
    vi.restoreAllMocks();
    show.mockReset();
});

// Whether the visit goes on.
function leave(visit: object = {}) {
    const detail = { visit: { method: 'get', prefetch: false, only: [], except: [], ...visit } };
    return document.dispatchEvent(new CustomEvent('inertia:before', { detail, cancelable: true }));
}

const closeTab = () => window.dispatchEvent(new Event('beforeunload', { cancelable: true }));

describe('useUnsavedChanges', () => {
    it('asks before a visit elsewhere and before the tab closes, once the form has changed', () => {
        const confirm = vi.spyOn(window, 'confirm').mockReturnValue(false);
        const { rerender } = renderHook((isDirty: boolean) => useUnsavedChanges(isDirty), { initialProps: false });
        expect([leave(), closeTab()]).toEqual([true, true]);

        rerender(true);
        expect([leave(), closeTab()]).toEqual([false, false]);
        expect(confirm).toHaveBeenCalledExactlyOnceWith("Leave this page? Your changes aren't saved.");
        expect([leave({ method: 'patch' }), leave({ prefetch: true }), leave({ only: ['can'] })]).toEqual([
            true,
            true,
            true,
        ]);

        confirm.mockReturnValue(true);
        expect(leave()).toBe(true);
    });

    it("asks once for a visit that leaves two changed forms, a page's and its modal's", () => {
        const confirm = vi.spyOn(window, 'confirm').mockReturnValue(true);
        renderHook(() => useUnsavedChanges(true));
        renderHook(() => useUnsavedChanges(true));
        expect(leave()).toBe(true);
        expect(confirm).toHaveBeenCalledOnce();

        confirm.mockReturnValue(false);
        expect(leave()).toBe(false);
        expect(confirm).toHaveBeenCalledTimes(2);
    });

    it('asks nothing on a panel without the alerts', () => {
        mockPanel({ withoutUnsavedChangesAlerts: true });
        const confirm = vi.spyOn(window, 'confirm');
        renderHook(() => useUnsavedChanges(true));
        expect([leave(), closeTab()]).toEqual([true, true]);
        expect(confirm).not.toHaveBeenCalled();
    });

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
