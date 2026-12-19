// @vitest-environment jsdom
import { router } from '@inertiajs/react';
import { act, cleanup, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { DataTableLive } from '@/components/table/data-table-live';
import { english } from '@/test/catalog';
import { RECORDS_CHANGED } from '@halogenhq/core';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => ({ props: { panel: { locale: 'en', catalogUrl: english } } }),
}));

beforeEach(() => {
    vi.useFakeTimers();
    vi.spyOn(router, 'reload').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    if (vi.isFakeTimers()) vi.runOnlyPendingTimers();
    vi.useRealTimers();
    vi.restoreAllMocks();
});

const only = ['records', 'tabCounts'];

// The page's live props listen on the event's channel. Answers whether Inertia goes on to reload them.
function hear(event: string, props: string[], payload: Record<string, unknown> = {}) {
    const channel = { name: 'comments.forge', type: 'private' };
    let reloads = true;
    act(() => {
        reloads = document.dispatchEvent(
            new CustomEvent('inertia:live', { cancelable: true, detail: { props, channel, event, payload } }),
        );
    });
    return reloads;
}

function write(keys: number[]) {
    return { panel: '/admin', tenant: 'forge', resource: 'comments', keys, actor: 2, deleted: false };
}

describe('DataTableLive', () => {
    it("counts each of the host's events that the list follows in its pill, and each record that a write changed", () => {
        render(<DataTableLive resource="comments" auto={false} only={only} />);
        expect(hear('CommentPosted', ['tabCounts', 'records'], { publication: 'forge', comment: 7 })).toBe(false);
        expect(hear('CommentPosted', ['tabCounts', 'records'], { publication: 'forge', comment: 8 })).toBe(false);
        expect(screen.getByRole('button', { name: '2 updated · Refresh' })).toBeTruthy();

        expect(hear(RECORDS_CHANGED, ['records'], write([3, 4]))).toBe(false);
        expect(hear(RECORDS_CHANGED, ['records'], write([4]))).toBe(false);
        expect(screen.getByRole('button', { name: '4 updated · Refresh' }), 'a record counts once').toBeTruthy();

        expect(
            hear('halogen.notification', ['unreadNotificationsCount']),
            'a prop of the page that the list has none of',
        ).toBe(true);
        expect(screen.getByRole('button', { name: '4 updated · Refresh' })).toBeTruthy();
        vi.runAllTimers();
        expect(router.reload).not.toHaveBeenCalled();
    });

    it("reloads a list that refreshes on its own from its first page on the host's event", () => {
        render(<DataTableLive resource="comments" auto only={only} reset={['records']} />);
        expect(hear('CommentPosted', ['tabCounts'], { publication: 'forge', comment: 7 })).toBe(false);
        vi.advanceTimersByTime(0);
        expect(router.reload).toHaveBeenCalledWith({ only, reset: ['records'], preserveErrors: true });
        expect(screen.queryByRole('button')).toBeNull();
    });

    it('reloads a list that refreshes on its own at most once every two seconds, with the other props it feeds', () => {
        render(<DataTableLive resource="comments" auto only={only} reset={['records']} />);
        hear(RECORDS_CHANGED, ['records'], write([1]));
        vi.advanceTimersByTime(0);
        expect(router.reload).toHaveBeenCalledTimes(1);

        hear(RECORDS_CHANGED, ['records'], write([2]));
        vi.advanceTimersByTime(500);
        hear(RECORDS_CHANGED, ['records', 'navigationBadges'], write([3]));
        vi.advanceTimersByTime(1499);
        expect(router.reload, 'a run of events waits for the interval').toHaveBeenCalledTimes(1);
        vi.advanceTimersByTime(1);
        expect(router.reload).toHaveBeenCalledTimes(2);
        expect(router.reload).toHaveBeenLastCalledWith({
            only: [...only, 'navigationBadges'],
            reset: ['records'],
            preserveErrors: true,
        });
        vi.runAllTimers();
        expect(router.reload).toHaveBeenCalledTimes(2);
    });
});
