// @vitest-environment jsdom
import type { FormStore } from '@halogenhq/core';
import { router, type VisitOptions } from '@inertiajs/core';
import { renderHook } from '@testing-library/react';
import { act } from 'react';
import { describe, expect, it, vi } from 'vitest';
import type { Presence } from '@/hooks/use-field-focus';
import { useLiveRecord } from '@/hooks/use-live-record';
import { RECORDS_CHANGED } from '@halogenhq/core';

const form = { values: {}, processing: false, isEditing: true };
const store = { subscribe: () => () => {}, getSnapshot: () => form, mergeRecord: () => {} } as unknown as FormStore;
const presence = { members: [], member: () => undefined, focusedOn: () => [], focus: () => {} } satisfies Presence;

// Answers whether the partial reload goes ahead.
function reloads(url: string, only: string[]) {
    const visit = { url: new URL(url, window.location.href), only, except: [] };
    return document.dispatchEvent(new CustomEvent('inertia:before', { cancelable: true, detail: { visit } }));
}

// As the channel of post 7's record tells it.
function written(deleted: boolean) {
    const payload = { panel: '/admin', resource: 'posts', keys: [7], actor: 2, deleted };
    const detail = { props: ['record'], event: RECORDS_CHANGED, payload };
    return document.dispatchEvent(new CustomEvent('inertia:live', { cancelable: true, detail }));
}

describe('useLiveRecord', () => {
    it('reloads nothing of the page once another user deleted its record, and still lets the user leave', () => {
        window.history.replaceState(null, '', '/admin/posts/7/edit');
        const { result } = renderHook(() => useLiveRecord(store, 'posts', presence));
        expect(reloads('/admin/posts/7/edit', ['navigationBadges']), 'a reload of the badges before the delete').toBe(
            true,
        );

        // The delete action's run follows the delete on the record's channel, as any action's does.
        act(() => {
            written(true);
            written(false);
        });
        expect(result.current, 'the delete stays the last change').toEqual({ by: undefined, deleted: true });
        expect(reloads('/admin/posts/7/edit', ['navigationBadges']), 'the page is gone').toBe(false);
        expect(reloads('/admin/posts', []), 'a visit away').toBe(true);
    });

    it('reloads the record that another user saved, again after a write that overtakes the reload', () => {
        const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
        renderHook(() => useLiveRecord(store, 'posts', presence));
        act(() => {
            written(false);
        });
        expect(reload).toHaveBeenCalledTimes(1);

        const { only, onCancelToken, onCancel, onFinish } = reload.mock.calls[0][0] as VisitOptions;
        expect(only).toEqual(['record']);
        // As Inertia cancels the reload.
        const cancel = vi.fn(() => {
            onCancel?.();
            onFinish?.({} as never);
        });
        onCancelToken?.({ cancel });
        const write = (name: 'start' | 'finish') =>
            act(() => {
                document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit: { method: 'patch' } } }));
            });
        write('start');
        expect(cancel).toHaveBeenCalledTimes(1);
        expect(reload).toHaveBeenCalledTimes(1);
        write('finish');
        expect(reload).toHaveBeenCalledTimes(2);
        vi.restoreAllMocks();
    });
});
