// @vitest-environment jsdom
import type { PendingVisit } from '@inertiajs/core';
import { router } from '@inertiajs/core';
import { afterEach, beforeEach, describe, expect, it, vi, type Mock } from 'vitest';
import {
    awaitsAnotherPage,
    isPageVisit,
    SLOW_VISIT_DELAY,
    watchLandings,
    watchPageVisits,
    watchSlowVisits,
} from './slow-visits';

let ids = 0;

function visit(path: string, options: Partial<PendingVisit> = {}): PendingVisit {
    return {
        id: `visit-${ids++}`,
        method: 'get',
        url: new URL(path, 'http://localhost'),
        only: [],
        except: [],
        reset: [],
        async: false,
        prefetch: false,
        component: null,
        ...options,
    } as PendingVisit;
}

function fire(type: 'before' | 'finish', detail: PendingVisit) {
    document.dispatchEvent(new CustomEvent(`inertia:${type}`, { detail: { visit: detail }, cancelable: true }));
}

// The visit goes out unless a listener refuses it, which its watcher learns once the event is over.
async function start(detail: PendingVisit) {
    fire('before', detail);
    await Promise.resolve();
}

describe('watchPageVisits', () => {
    let seen: (string | undefined)[];
    let stops: (() => void)[];

    beforeEach(() => {
        window.history.replaceState(null, '', '/admin/posts');
        seen = [];
        stops = [watchPageVisits((url) => seen.push(url))];
    });

    afterEach(() => stops.forEach((stop) => stop()));

    const landed = (detail: object) =>
        document.dispatchEvent(new CustomEvent('inertia:navigate', { detail: { type: 'visit', ...detail } }));

    it('tells the address of the visit from the click until it finishes', async () => {
        const comments = visit('/admin/comments?tab=pending');
        await start(comments);
        expect(seen).toEqual(['/admin/comments?tab=pending']);
        fire('finish', comments);
        expect(seen).toEqual(['/admin/comments?tab=pending', undefined]);
    });

    it('forgets a visit that took over a prefetch, which never finishes, as its page shows', async () => {
        const comments = visit('/admin/comments');
        await start(comments);
        landed({ visitId: 'another' });
        expect(seen).toEqual(['/admin/comments']);
        landed({ visitId: comments.id });
        expect(seen).toEqual(['/admin/comments', undefined]);
    });

    it('forgets a visit that fails, and one that a visit within the page or the history takes over', async () => {
        for (const type of ['networkError', 'httpException']) {
            await start(visit('/admin/comments'));
            document.dispatchEvent(new CustomEvent(`inertia:${type}`, { detail: {}, cancelable: true }));
            expect(seen.splice(0)).toEqual(['/admin/comments', undefined]);
        }
        await start(visit('/admin/comments'));
        await start(visit('/admin/posts?page=2'));
        expect(seen.splice(0)).toEqual(['/admin/comments', undefined]);
        await start(visit('/admin/comments'));
        landed({ type: 'history' });
        expect(seen).toEqual(['/admin/comments', undefined]);
    });

    it('ignores a prefetch, a reload and a visit that a changed form refuses', async () => {
        await start(visit('/admin/comments', { prefetch: true, async: true }));
        await start(visit('/admin/posts', { only: ['records'] }));
        stops.push(router.on('before', () => false));
        await start(visit('/admin/comments'));
        expect(seen).toEqual([]);
    });
});

describe('isPageVisit', () => {
    it('holds for a visit that brings a whole page, on another path or the same one', () => {
        expect(isPageVisit(visit('/admin/comments'))).toBe(true);
        expect(isPageVisit(visit('/admin/posts?search=rust'))).toBe(true);
        expect(isPageVisit(visit('/admin/posts/create', { component: 'Halogen/Resources/Create' }))).toBe(true);
    });

    it('leaves out a write, a prefetch, and a reload that the page sends by itself or for some of its props', () => {
        expect(isPageVisit(visit('/admin/posts/1', { method: 'post' }))).toBe(false);
        expect(isPageVisit(visit('/admin/comments', { prefetch: true }))).toBe(false);
        expect(isPageVisit(visit('/admin/posts', { async: true }))).toBe(false);
        expect(isPageVisit(visit('/admin/posts', { only: ['records'] }))).toBe(false);
        expect(isPageVisit(visit('/admin/posts', { except: ['record'] }))).toBe(false);
        expect(isPageVisit(visit('/admin/posts', { reset: ['records'] }))).toBe(false);
    });
});

describe('awaitsAnotherPage', () => {
    const here = { pathname: '/admin/posts' };

    it('holds for a visit to another page whose component the server names', () => {
        expect(awaitsAnotherPage(visit('/admin/comments'), here)).toBe(true);
    });

    it('leaves out the visits that render at once or keep the page', () => {
        expect(awaitsAnotherPage(visit('/admin/posts?page=2'), here)).toBe(false);
        expect(awaitsAnotherPage(visit('/admin/comments', { prefetch: true }), here)).toBe(false);
        expect(awaitsAnotherPage(visit('/admin/comments', { async: true }), here)).toBe(false);
        expect(awaitsAnotherPage(visit('/admin/comments', { only: ['records'] }), here)).toBe(false);
        expect(awaitsAnotherPage(visit('/admin/posts/create', { component: 'Halogen/Resources/Create' }), here)).toBe(
            false,
        );
        expect(awaitsAnotherPage(visit('/admin/posts/1', { method: 'put' }), here)).toBe(false);
    });
});

describe('watchSlowVisits', () => {
    let slow: Mock<(url: string | undefined) => void>;
    let stop: () => void;

    beforeEach(() => {
        vi.useFakeTimers();
        window.history.replaceState(null, '', '/admin/posts');
        slow = vi.fn<(url: string | undefined) => void>();
        stop = watchSlowVisits(slow);
    });

    afterEach(() => {
        stop();
        if (vi.isFakeTimers()) vi.runOnlyPendingTimers();
        vi.useRealTimers();
    });

    it('waits the delay before a visit to another page counts as slow, until it finishes', async () => {
        const comments = visit('/admin/comments');
        await start(comments);
        vi.advanceTimersByTime(SLOW_VISIT_DELAY - 1);
        expect(slow).not.toHaveBeenCalled();
        vi.advanceTimersByTime(1);
        expect(slow).toHaveBeenLastCalledWith('/admin/comments');
        fire('finish', comments);
        expect(slow).toHaveBeenLastCalledWith(undefined);
    });

    it('never calls a visit that lands within the delay slow', async () => {
        const comments = visit('/admin/comments');
        await start(comments);
        vi.advanceTimersByTime(SLOW_VISIT_DELAY - 1);
        fire('finish', comments);
        vi.advanceTimersByTime(SLOW_VISIT_DELAY);
        expect(slow).not.toHaveBeenCalledWith('/admin/comments');
    });

    it('follows the visit that supersedes another, whose finish it ignores', async () => {
        const comments = visit('/admin/comments');
        const tags = visit('/admin/tags');
        await start(comments);
        vi.advanceTimersByTime(SLOW_VISIT_DELAY / 2);
        await start(tags);
        fire('finish', comments);
        vi.advanceTimersByTime(SLOW_VISIT_DELAY / 2);
        expect(slow).not.toHaveBeenCalled();
        vi.advanceTimersByTime(SLOW_VISIT_DELAY / 2);
        expect(slow).toHaveBeenLastCalledWith('/admin/tags');
        fire('finish', tags);
        expect(slow).toHaveBeenLastCalledWith(undefined);
    });

    it('ignores a reload of the page it is on', async () => {
        await start(visit('/admin/posts', { only: ['records'] }));
        vi.advanceTimersByTime(SLOW_VISIT_DELAY * 2);
        expect(slow).not.toHaveBeenCalled();
    });
});

describe('watchLandings', () => {
    const land = vi.fn();
    let stop: () => void;
    const emit = (type: string, detail: object) =>
        document.dispatchEvent(new CustomEvent(`inertia:${type}`, { detail }));
    const finish = async (options: object = {}) => {
        const done = { ...visit('/admin/posts/1'), completed: true, preserveState: false, ...options };
        emit('start', { visit: done });
        emit('finish', { visit: done });
        await Promise.resolve();
    };

    beforeEach(() => {
        land.mockClear();
        document.body.innerHTML = '<button></button>';
        stop = watchLandings(land);
    });
    afterEach(() => stop());

    it('tells of another page once, and not of the first', async () => {
        emit('navigate', { type: 'initial' });
        expect(land).not.toHaveBeenCalled();
        const done = { ...visit('/admin/posts'), completed: true, preserveState: false };
        emit('start', { visit: done });
        emit('navigate', { type: 'visit' });
        emit('finish', { visit: done });
        await Promise.resolve();
        expect(land).toHaveBeenCalledOnce();
    });

    it('tells of the same page when it drew again without what had the focus', async () => {
        await finish({ preserveState: true });
        await finish({ only: ['records'] });
        await finish({ method: 'post' });
        await finish({ completed: false });
        document.querySelector('button')!.focus();
        await finish();
        expect(land).not.toHaveBeenCalled();
        document.querySelector('button')!.remove();
        await finish();
        expect(land).toHaveBeenCalledOnce();
    });
});
