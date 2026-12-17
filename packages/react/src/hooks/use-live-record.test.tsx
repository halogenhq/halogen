// @vitest-environment jsdom
import { RECORDS_CHANGED, type FormStore } from '@halogenhq/core';
import { router } from '@inertiajs/core';
import { renderHook } from '@testing-library/react';
import { act } from 'react';
import { expect, it, vi } from 'vitest';
import type { Presence } from '@/hooks/use-field-focus';
import { useLiveRecord } from '@/hooks/use-live-record';

const form = { values: {}, processing: false, isEditing: true };
const store = { subscribe: () => () => {}, getSnapshot: () => form, mergeRecord: () => {} } as unknown as FormStore;
const presence = { members: [], member: () => undefined, focusedOn: () => [], focus: () => {} } satisfies Presence;

it('follows the writes of the others until it unmounts', () => {
    const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
    const written = () => {
        const payload = { panel: '/admin', resource: 'posts', keys: [7], actor: 2, deleted: false };
        const detail = { props: ['record'], event: RECORDS_CHANGED, payload };
        return document.dispatchEvent(new CustomEvent('inertia:live', { cancelable: true, detail }));
    };
    const { result, unmount } = renderHook(() => useLiveRecord(store, 'posts', presence));
    expect(result.current).toBeNull();
    act(() => {
        written();
    });
    expect(result.current).toEqual({ by: undefined, deleted: false });
    expect(reload).toHaveBeenCalledOnce();
    unmount();
    expect(written(), 'Inertia reloads the props itself').toBe(true);
    vi.restoreAllMocks();
});
