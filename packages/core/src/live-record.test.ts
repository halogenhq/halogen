// @vitest-environment jsdom
import { router, type VisitOptions } from '@inertiajs/core';
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import { RECORDS_CHANGED } from './broadcast-events';
import type { PresenceMember } from './contract.gen';
import type { FormStore } from './form-store';
import { createLiveRecord } from './live-record';
import { trackVisits } from './writes';

const minh: PresenceMember = { name: 'Minh' } as PresenceMember;
let form: { values: Record<string, unknown>; processing: boolean };
const listeners = new Set<() => void>();
const mergeRecord = vi.fn();
const store = {
    subscribe: (listener: () => void) => {
        listeners.add(listener);
        return () => listeners.delete(listener);
    },
    getSnapshot: () => form,
    mergeRecord,
} as unknown as FormStore;
const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
let stopTracking = () => {};
let live: ReturnType<typeof createLiveRecord>;
let leave = () => {};

const fire = (name: string, detail: object) =>
    document.dispatchEvent(new CustomEvent(`inertia:${name}`, { cancelable: true, detail }));

// Answers whether the partial reload goes ahead.
const reloads = (url: string, only: string[]) =>
    fire('before', { visit: { url: new URL(url, window.location.href), only, except: [] } });

// As the channel of post 7's record tells it.
const written = (change: { deleted?: boolean; resource?: string } = {}) =>
    fire('live', {
        props: ['record'],
        event: RECORDS_CHANGED,
        payload: { panel: '/admin', resource: 'posts', keys: [7], actor: 2, deleted: false, ...change },
    });

const write = (name: 'start' | 'finish') => fire(name, { visit: { method: 'patch' } });

const asked = () => reload.mock.lastCall![0] as VisitOptions;

beforeAll(() => {
    stopTracking = trackVisits();
});

beforeEach(() => {
    form = { values: {}, processing: false };
    live = createLiveRecord(store);
    leave = live.follow('posts', (id) => (id === 2 ? minh : undefined));
});

afterEach(() => {
    leave();
    vi.clearAllMocks();
});

afterAll(() => stopTracking());

describe('createLiveRecord', () => {
    it('merges the record that another user saved from the values that the form holds as the reload begins', () => {
        const listener = vi.fn();
        live.subscribe(listener);
        expect(written(), "Inertia's own reload is held back").toBe(false);
        expect(listener).toHaveBeenCalledOnce();
        expect(live.getSnapshot()).toEqual({ by: minh, deleted: false });
        expect(asked().only).toEqual(['record', 'actionStates']);

        form = { ...form, values: { title: 'Typed' } };
        asked().onStart?.({} as never);
        form = { ...form, values: { title: 'Typed since' } };
        asked().onSuccess?.({ props: { record: { id: 7 } } } as never);
        expect(mergeRecord).toHaveBeenCalledExactlyOnceWith({ id: 7 }, { title: 'Typed' });
    });

    it('waits for a write, and reloads again after one that overtakes the reload', () => {
        write('start');
        written();
        expect(reload).not.toHaveBeenCalled();
        write('finish');
        expect(reload).toHaveBeenCalledTimes(1);

        // As Inertia cancels the reload.
        const { onCancelToken, onCancel, onFinish } = asked();
        const cancel = vi.fn(() => {
            onCancel?.();
            onFinish?.({} as never);
        });
        onCancelToken?.({ cancel });
        write('start');
        expect(cancel).toHaveBeenCalledOnce();
        expect(reload).toHaveBeenCalledTimes(1);
        write('finish');
        expect(reload).toHaveBeenCalledTimes(2);
    });

    it("waits for the form's own save", () => {
        form = { ...form, processing: true };
        written();
        expect(reload).not.toHaveBeenCalled();
        form = { ...form, processing: false };
        listeners.forEach((listener) => listener());
        expect(reload).toHaveBeenCalledOnce();
    });

    it('reloads nothing of the page once the record is deleted, and lets the user leave', () => {
        window.history.replaceState(null, '', '/admin/posts/7/edit');
        expect(reloads('/admin/posts/7/edit', ['navigationBadges']), 'before the delete').toBe(true);

        // The delete action's run follows the delete on the record's channel, as any action's does.
        written({ deleted: true });
        written();
        expect(live.getSnapshot(), 'the delete stays the last change').toEqual({ by: minh, deleted: true });
        expect(reload).not.toHaveBeenCalled();
        expect(reloads('/admin/posts/7/edit', ['navigationBadges']), 'the page is gone').toBe(false);
        expect(reloads('/admin/posts', []), 'a visit away').toBe(true);
    });

    it('merges the record as saved into the form of a page from before a write of this tab', () => {
        write('start');
        write('finish');
        window.dispatchEvent(new PopStateEvent('popstate', { state: { page: {} } }));
        leave();
        leave = createLiveRecord(store).follow('posts', () => undefined);
        expect(asked().only).toEqual(['record', 'actionStates']);
        asked().onStart?.({} as never);
        asked().onSuccess?.({ props: { record: { id: 7 } } } as never);
        expect(mergeRecord).toHaveBeenCalledExactlyOnceWith({ id: 7 }, {});
        // The next page is one that the user goes on to.
        window.dispatchEvent(new PopStateEvent('popstate', { state: null }));
        leave();
        reload.mockClear();
        leave = createLiveRecord(store).follow('posts', () => undefined);
        expect(reload).not.toHaveBeenCalled();
    });

    it("leaves another resource's records and, once it stops, everything to Inertia", () => {
        expect(written({ resource: 'comments' })).toBe(true);
        leave();
        expect(written()).toBe(true);
        expect(live.getSnapshot()).toBeNull();
    });
});
