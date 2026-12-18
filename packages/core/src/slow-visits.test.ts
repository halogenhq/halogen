// @vitest-environment jsdom
import type { PendingVisit } from '@inertiajs/core';
import { afterEach, beforeEach, describe, expect, it, vi, type Mock } from 'vitest';
import { awaitsAnotherPage, isPageVisit, SLOW_VISIT_DELAY, watchSlowVisits } from './slow-visits';

function visit(path: string, options: Partial<PendingVisit> = {}): PendingVisit {
    return {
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

function fire(type: 'start' | 'finish', detail: PendingVisit) {
    document.dispatchEvent(new CustomEvent(`inertia:${type}`, { detail: { visit: detail } }));
}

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
    let slow: Mock<(slow: boolean) => void>;
    let stop: () => void;

    beforeEach(() => {
        vi.useFakeTimers();
        window.history.replaceState(null, '', '/admin/posts');
        slow = vi.fn<(slow: boolean) => void>();
        stop = watchSlowVisits(slow);
    });

    afterEach(() => {
        stop();
        if (vi.isFakeTimers()) vi.runOnlyPendingTimers();
        vi.useRealTimers();
    });

    it('waits the delay before a visit to another page counts as slow, until it finishes', () => {
        const comments = visit('/admin/comments');
        fire('start', comments);
        vi.advanceTimersByTime(SLOW_VISIT_DELAY - 1);
        expect(slow).not.toHaveBeenCalled();
        vi.advanceTimersByTime(1);
        expect(slow).toHaveBeenLastCalledWith(true);
        fire('finish', comments);
        expect(slow).toHaveBeenLastCalledWith(false);
    });

    it('never calls a visit that lands within the delay slow', () => {
        const comments = visit('/admin/comments');
        fire('start', comments);
        vi.advanceTimersByTime(SLOW_VISIT_DELAY - 1);
        fire('finish', comments);
        vi.advanceTimersByTime(SLOW_VISIT_DELAY);
        expect(slow).not.toHaveBeenCalledWith(true);
    });

    it('follows the visit that supersedes another, whose finish it ignores', () => {
        const comments = visit('/admin/comments');
        const tags = visit('/admin/tags');
        fire('start', comments);
        vi.advanceTimersByTime(SLOW_VISIT_DELAY / 2);
        fire('start', tags);
        fire('finish', comments);
        vi.advanceTimersByTime(SLOW_VISIT_DELAY / 2);
        expect(slow).not.toHaveBeenCalled();
        vi.advanceTimersByTime(SLOW_VISIT_DELAY / 2);
        expect(slow).toHaveBeenLastCalledWith(true);
        fire('finish', tags);
        expect(slow).toHaveBeenLastCalledWith(false);
    });

    it('ignores a reload of the page it is on', () => {
        fire('start', visit('/admin/posts', { only: ['records'] }));
        vi.advanceTimersByTime(SLOW_VISIT_DELAY * 2);
        expect(slow).not.toHaveBeenCalled();
    });
});
