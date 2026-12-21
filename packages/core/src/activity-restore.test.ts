import { http, type HttpRequestConfig } from '@inertiajs/core';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { ActivityChange, ActivityEntry } from './contract.gen';
import { previewRestore, restorableFields, restoreWrite } from './activity-restore';

afterEach(() => vi.restoreAllMocks());

const change = (field: string, restorable?: boolean): ActivityChange => ({
    field,
    label: field,
    old: 'before',
    new: 'after',
    ...(restorable ? { restorable } : {}),
});

const entry: Pick<ActivityEntry, 'changes' | 'restoreUrl'> = {
    restoreUrl: '/admin/posts/5/activity/01K7XRWX0E4CMFRGZ8F5T0XFJN/restore',
    changes: [change('title', true), change('tags'), change('excerpt', true)],
};

function serve(data: unknown) {
    const request = vi.fn<(config: HttpRequestConfig) => Promise<object>>().mockResolvedValue({
        status: 200,
        data: JSON.stringify(data),
        headers: {},
    });
    vi.spyOn(http, 'getClient').mockReturnValue({ request } as never);
    return request;
}

describe('restoring an entry', () => {
    it('offers the changes that the viewer may restore, and none without a restore', () => {
        expect(restorableFields(entry)).toEqual(['title', 'excerpt']);
        expect(restorableFields({ ...entry, restoreUrl: undefined })).toEqual([]);
    });

    it('previews one field by name, and the whole entry without one', async () => {
        const request = serve({
            changes: [change('title'), change('slug')],
            version: 3,
        });
        const preview = await previewRestore(entry, ['title']);
        expect(preview).toEqual({ changes: [change('title')], version: 3 });
        await previewRestore(entry, ['title', 'excerpt']);
        expect(request.mock.calls.map(([config]) => [config.method, config.params])).toEqual([
            ['get', { field: 'title' }],
            ['get', undefined],
        ]);
    });

    it('sends back the version that the preview read', () => {
        expect(restoreWrite(['title'], { changes: [], version: 3 })).toEqual({
            fields: ['title'],
            version: 3,
        });
        expect(restoreWrite(['title'], { changes: [] })).toEqual({
            fields: ['title'],
        });
        expect(restoreWrite([], { changes: [] })).toBeUndefined();
    });
});
