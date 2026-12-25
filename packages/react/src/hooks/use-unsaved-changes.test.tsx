// @vitest-environment jsdom
import { followSession, isLeavingForUpdate, isVisitingConfirmation, type Panel } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { cleanup, fireEvent, render, renderHook, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { LeavePrompt } from '@/components/leave-prompt';
import { useUnsavedChanges } from '@/hooks/use-unsaved-changes';
import { PanelProvider } from '@/lib/panel-context';
import { english } from '@/test/catalog';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(),
}));

vi.mock('@halogenhq/core', async (original) => {
    const core = await original<typeof import('@halogenhq/core')>();
    return {
        ...core,
        isLeavingForUpdate: vi.fn(core.isLeavingForUpdate),
        isVisitingConfirmation: vi.fn(core.isVisitingConfirmation),
    };
});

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
    it('asks before a visit elsewhere and before the tab closes, once the form has changed', async () => {
        render(<LeavePrompt />);
        const { rerender } = renderHook((isDirty: boolean) => useUnsavedChanges(isDirty), {
            initialProps: false,
            wrapper: PanelProvider,
        });
        expect([leave(), closeTab()]).toEqual([true, true]);

        rerender(true);
        expect([leave({ method: 'patch' }), leave({ prefetch: true }), leave({ only: ['can'] })]).toEqual([
            true,
            true,
            true,
        ]);
        expect(screen.queryByRole('alertdialog')).toBeNull();
        expect([leave(), closeTab()]).toEqual([false, false]);
        const dialog = await screen.findByRole('alertdialog', { name: 'Discard your changes?' });
        fireEvent.click(within(dialog).getByRole('button', { name: 'Keep editing' }));
        await waitFor(() => expect(screen.queryByRole('alertdialog')).toBeNull());
        expect(router.visit).not.toHaveBeenCalled();
    });

    it("asks once for two changed forms, a page's and its modal's, and goes on with the same visit", async () => {
        const passed: boolean[] = [];
        vi.mocked(router.visit).mockImplementation((url, options) => void passed.push(leave({ url, ...options })));
        render(<LeavePrompt />);
        renderHook(() => useUnsavedChanges(true), { wrapper: PanelProvider });
        renderHook(() => useUnsavedChanges(true), { wrapper: PanelProvider });
        const url = new URL('/admin/comments', location.href);
        expect(leave({ id: 'visit-1', url, preserveScroll: true })).toBe(false);
        fireEvent.click(await screen.findByRole('button', { name: 'Discard changes' }));
        expect(router.visit).toHaveBeenCalledExactlyOnceWith(
            url,
            expect.objectContaining({ method: 'get', preserveScroll: true }),
        );
        expect(vi.mocked(router.visit).mock.lastCall![1]).not.toHaveProperty('id');
        expect(passed).toEqual([true]);
        expect(leave(), 'the next visit asks again').toBe(false);
    });

    it('asks before the visit to the confirm page, though it writes', () => {
        renderHook(() => useUnsavedChanges(true), { wrapper: PanelProvider });
        vi.mocked(isVisitingConfirmation).mockReturnValueOnce(true);
        expect(leave({ method: 'post' })).toBe(false);
        expect(leave({ method: 'post' }), 'another write stays on the form').toBe(true);
    });

    it("asks nothing as a save's redirect loads another page of an updated panel", () => {
        renderHook(() => useUnsavedChanges(true), { wrapper: PanelProvider });
        vi.mocked(isLeavingForUpdate).mockReturnValueOnce(true);
        expect(closeTab()).toBe(true);
        expect(closeTab()).toBe(false);
    });

    it('asks nothing on a panel without the alerts', () => {
        mockPanel({ withoutUnsavedChangesAlerts: true });
        renderHook(() => useUnsavedChanges(true));
        expect([leave(), closeTab()]).toEqual([true, true]);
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
