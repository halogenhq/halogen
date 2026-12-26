// @vitest-environment jsdom
import { followSession, isLeavingForUpdate, isVisitingConfirmation } from '@halogenhq/core';
import { router } from '@inertiajs/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { tick } from 'svelte';
import { useUnsavedChanges } from '@/lib/use-unsaved-changes.svelte';
import { page } from '@/test/page.svelte';
import { run } from '@/test/render';

vi.mock('@halogenhq/core', async (original) => {
    const core = await original<typeof import('@halogenhq/core')>();
    return {
        ...core,
        isLeavingForUpdate: vi.fn(core.isLeavingForUpdate),
        isVisitingConfirmation: vi.fn(core.isVisitingConfirmation),
    };
});

const panel = page.props.panel as Record<string, unknown>;
const show = vi.fn();
let stop: () => void;

// The `401` that a poll gets once the session has ended.
function poll() {
    const response = { status: 401, data: { message: 'Unauthenticated.' }, headers: {} };
    document.dispatchEvent(new CustomEvent('inertia:httpException', { detail: { response }, cancelable: true }));
}

beforeEach(() => {
    vi.spyOn(router, 'visit').mockImplementation(() => {});
    stop = followSession({ show, dismiss: vi.fn() });
});

afterEach(() => {
    stop();
    vi.restoreAllMocks();
    show.mockReset();
    delete panel.withoutUnsavedChangesAlerts;
});

// Whether the visit goes on.
function leave(visit: object = {}) {
    const detail = { visit: { method: 'get', prefetch: false, only: [], except: [], ...visit } };
    return document.dispatchEvent(new CustomEvent('inertia:before', { detail, cancelable: true }));
}

const closeTab = () => window.dispatchEvent(new Event('beforeunload', { cancelable: true }));

function form(dirty: boolean) {
    let isDirty = $state(dirty);
    const { unmount } = run(() => useUnsavedChanges(() => isDirty));
    const change = async (dirty: boolean) => {
        isDirty = dirty;
        await tick();
    };
    return { change, unmount };
}

describe('useUnsavedChanges', () => {
    it('asks before a visit elsewhere and before the tab closes, once the form has changed', async () => {
        const { change } = form(false);
        expect([leave(), closeTab()]).toEqual([true, true]);
        await change(true);
        expect([leave({ method: 'patch' }), leave({ prefetch: true }), leave({ only: ['can'] })]).toEqual([
            true,
            true,
            true,
        ]);
        expect([leave(), closeTab()]).toEqual([false, false]);
    });

    it('asks before the visit to the confirm page, though it writes', () => {
        form(true);
        vi.mocked(isVisitingConfirmation).mockReturnValueOnce(true);
        expect(leave({ method: 'post' })).toBe(false);
        expect(leave({ method: 'post' }), 'another write stays on the form').toBe(true);
    });

    it("asks nothing as a save's redirect loads another page of an updated panel", () => {
        form(true);
        vi.mocked(isLeavingForUpdate).mockReturnValueOnce(true);
        expect(closeTab()).toBe(true);
        expect(closeTab()).toBe(false);
    });

    it('asks nothing on a panel without the alerts', () => {
        panel.withoutUnsavedChangesAlerts = true;
        form(true);
        expect([leave(), closeTab()]).toEqual([true, true]);
    });

    it('keeps the page of an ended session while the form holds unsaved values', async () => {
        const { change, unmount } = form(false);
        poll();
        expect(router.visit).toHaveBeenCalledTimes(1);
        await change(true);
        poll();
        expect(show).toHaveBeenCalledOnce();
        expect(router.visit).toHaveBeenCalledTimes(1);
        await change(false);
        poll();
        expect(router.visit).toHaveBeenCalledTimes(2);
        await change(true);
        unmount();
        poll();
        expect(router.visit).toHaveBeenCalledTimes(3);
    });
});
