// @vitest-environment jsdom
import { http } from '@inertiajs/core';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { Action } from './contract.gen';
import { forgetUndo, undoUrl } from './undo';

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

    it('deletes the undo, and lets a failure go', async () => {
        const request = vi.fn().mockRejectedValue(new Error('offline'));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        await expect(forgetUndo('/admin/comments/undo/01J')).resolves.toBeUndefined();
        expect(request).toHaveBeenCalledWith(
            expect.objectContaining({ method: 'delete', url: '/admin/comments/undo/01J' }),
        );
    });
});
