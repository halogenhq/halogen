// @vitest-environment jsdom
import { http } from '@inertiajs/core';
import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest';
import type { Action } from './contract.gen';
import { forgetUndo, undoUrl } from './undo';
import { trackRequests } from './writes';

beforeAll(() => {
    trackRequests();
});

const action = (name: string, runUrl: string | null) => ({ name, label: name, runUrl }) as Action;

describe('undoUrl', () => {
    it("reads the run URL of the toast's Undo, and nothing of a toast without one", () => {
        const actions = [action('view', null), action('undo', '/admin/comments/undo/01J')];
        expect(undoUrl({ actions })).toBe('/admin/comments/undo/01J');
        expect(undoUrl({ actions: [action('view', null)] })).toBeUndefined();
    });
});

describe('forgetUndo', () => {
    afterEach(() => vi.restoreAllMocks());

    it('deletes the undo once no write is in flight, and lets a failure go', async () => {
        const request = vi.fn().mockRejectedValue(new Error('offline'));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        document.dispatchEvent(new CustomEvent('inertia:start', { detail: { visit: { method: 'post' } } }));
        const forgetting = forgetUndo('/admin/comments/undo/01J');
        await Promise.resolve();
        expect(request, 'it waits for the write in flight').not.toHaveBeenCalled();
        document.dispatchEvent(new CustomEvent('inertia:finish', { detail: { visit: { method: 'post' } } }));
        await expect(forgetting).resolves.toBeUndefined();
        expect(request).toHaveBeenCalledWith(
            expect.objectContaining({ method: 'delete', url: '/admin/comments/undo/01J' }),
        );
    });
});
