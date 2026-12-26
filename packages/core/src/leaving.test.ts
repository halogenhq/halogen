import { router, type PendingVisit } from '@inertiajs/core';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { getLeaving, keepEditing, leave, mayLeave, subscribeToLeaving } from './leaving';

const visitTo = (path: string) =>
    ({
        id: path,
        url: new URL(path, 'http://localhost'),
        method: 'get',
        completed: false,
        cancelled: false,
        interrupted: false,
    }) as PendingVisit;

beforeEach(() => void vi.spyOn(router, 'visit').mockImplementation(() => {}));
afterEach(() => vi.restoreAllMocks());

it('holds a visit once for all the forms that it leaves', () => {
    const changed = vi.fn();
    const stop = subscribeToLeaving(changed);
    const visit = visitTo('/posts');
    expect(mayLeave(visit)).toBe(false);
    expect(mayLeave(visit)).toBe(false);
    expect(getLeaving()).toMatchObject({ visit, open: true });
    expect(changed).toHaveBeenCalledOnce();
    stop();
    keepEditing();
    expect(changed).toHaveBeenCalledOnce();
});

it('closes the question and stays on the page', () => {
    mayLeave(visitTo('/posts'));
    keepEditing();
    expect(getLeaving()?.open).toBe(false);
    expect(router.visit).not.toHaveBeenCalled();
});

it('goes on with the same visit, which nothing holds again', () => {
    const visit = visitTo('/users');
    mayLeave(visit);
    vi.mocked(router.visit).mockImplementation(() => void expect(mayLeave(visitTo('/users'))).toBe(true));
    leave();
    expect(router.visit).toHaveBeenCalledExactlyOnceWith(visit.url, { method: 'get' });
    expect(getLeaving()?.open).toBe(false);
    expect(mayLeave(visitTo('/users'))).toBe(false);
});
