// @vitest-environment jsdom
import { RECORDS_CHANGED, type Component, type Filter, type FormStore } from '@halogenhq/core';
import { http, router } from '@inertiajs/vue3';
import { waitFor } from '@testing-library/vue';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { nextTick, ref } from 'vue';
import { getJson, useJson } from '@/lib/http';
import type { Presence } from '@/lib/use-field-focus';
import { useFilterLabels } from '@/lib/use-filter-labels';
import { useFormField, useFormStore } from '@/lib/use-form-store';
import { useListAnnouncement } from '@/lib/use-list-announcement';
import { useLiveRecord } from '@/lib/use-live-record';
import { useHasNavigation, useNavigation } from '@/lib/use-row-navigation';
import { catalogOf } from '@/test/catalog';
import { page } from '@/test/page';
import { run } from '@/test/render';

afterEach(() => void vi.restoreAllMocks());

function client(request: (config: Parameters<ReturnType<typeof http.getClient>['request']>[0]) => Promise<unknown>) {
    const mocked = vi.fn(request);
    vi.spyOn(http, 'getClient').mockReturnValue({ request: mocked } as unknown as ReturnType<typeof http.getClient>);
    return mocked;
}

const answer = (data: unknown) => Promise.resolve({ status: 200, data: JSON.stringify(data), headers: {} });

describe('useFormStore', () => {
    it("keeps the session's values as its options change, and saves them", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const url = ref('/admin/posts');
        const components = [{ component: 'TextInput', name: 'title', label: 'Title', required: false }] as Component[];
        const { result } = run(() => {
            const store = useFormStore(() => ({
                components,
                operation: 'create',
                endpoint: { method: 'post', url: url.value },
            }));
            return { store, field: useFormField(store, 'title') };
        });
        result.store.setValue('title', 'Lifetimes');
        url.value = '/admin/drafts';
        await nextTick();
        expect(result.field.value.value).toBe('Lifetimes');
        result.store.submit('post', '/admin/posts');
        expect(post).toHaveBeenCalledWith('/admin/posts', { title: 'Lifetimes' }, expect.any(Object));
    });
});

describe('useFilterLabels', () => {
    it("words a ternary's value as a screen's query holds it, JSON's true and false", () => {
        const published = { component: 'TernaryFilter', name: 'published', label: 'Published' } as Filter;
        const { result } = run(() =>
            useFilterLabels(() => ({
                filters: [published],
                values: { published: 'true' },
                optionsUrl: '/admin/posts',
            })),
        );
        expect(result.value.published).toEqual({ '1': 'Yes', '0': 'No', true: 'Yes', false: 'No' });
    });
});

describe('useListAnnouncement', () => {
    it("words what a list announces in the panel's language", async () => {
        const { result: announce } = run(() => useListAnnouncement());
        expect(announce({ type: 'results', count: 1, query: 'ru', loading: false })).toBe('1 result');
        expect(announce({ type: 'results', count: 2, query: 'ru', loading: false })).toBe('2 results');

        const panel = page.props.panel as Record<string, unknown>;
        const english = { ...panel };
        Object.assign(panel, {
            locale: 'vi',
            formattingLocale: 'vi',
            catalogUrl: catalogOf({ 'controls.results.other': ':count kết quả', 'controls.removed': 'Đã bỏ :label' }),
        });
        await nextTick();
        expect(announce({ type: 'results', count: 3, query: 'ha', loading: false })).toBe('3 kết quả');
        expect(announce({ type: 'removed', label: 'Rust' })).toBe('Đã bỏ Rust');
        Object.assign(panel, english);
    });
});

describe('useLiveRecord', () => {
    it('follows the writes of the others until it unmounts', async () => {
        const form = { values: {}, processing: false, isEditing: true };
        const store = {
            subscribe: () => () => {},
            getSnapshot: () => form,
            mergeRecord: () => {},
        } as unknown as FormStore;
        const presence = {
            members: [],
            member: () => undefined,
            focusedOn: () => [],
            focus: () => {},
        } as unknown as Presence;
        const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
        const written = () => {
            const payload = { panel: '/admin', resource: 'posts', keys: [7], actor: 2, deleted: false };
            const detail = { props: ['record'], event: RECORDS_CHANGED, payload };
            return document.dispatchEvent(new CustomEvent('inertia:live', { cancelable: true, detail }));
        };
        const { result, unmount } = run(() => useLiveRecord(store, 'posts', presence));
        await nextTick();
        expect(result.value).toBeNull();
        written();
        expect(result.value).toEqual({ by: undefined, deleted: false });
        expect(reload).toHaveBeenCalledOnce();
        unmount();
        expect(written(), 'Inertia reloads the props itself').toBe(true);
    });
});

describe('useNavigation', () => {
    it('tells whether the page shows rows that the keyboard moves along', () => {
        const { result: has } = run(() => useHasNavigation('rows'));
        expect(has.value).toBe(false);
        const { unmount } = run(() => useNavigation('rows'));
        expect(has.value).toBe(true);
        unmount();
        expect(has.value).toBe(false);
    });
});

describe('getJson', () => {
    it('reads the JSON of a GET', async () => {
        const request = client(() => answer([{ value: '7', label: 'Ann' }]));
        expect(await getJson('/admin/posts/fields/tags/options', { params: { search: 'an' } })).toEqual([
            { value: '7', label: 'Ann' },
        ]);
        expect(request).toHaveBeenCalledExactlyOnceWith(
            expect.objectContaining({
                method: 'get',
                url: '/admin/posts/fields/tags/options',
                params: { search: 'an' },
                headers: { Accept: 'application/json' },
            }),
        );
    });
});

describe('useJson', () => {
    it('reads the JSON of its URL and params, and aborts the read that a change replaces', async () => {
        const signals: AbortSignal[] = [];
        // The first record's read never answers, so only an abort ends it.
        const request = client(({ params, signal }) => {
            signals.push(signal as AbortSignal);
            return params?.record === '1' ? new Promise<never>(() => {}) : answer({ record: params?.record });
        });
        const record = ref('1');
        const { result } = run(() =>
            useJson<{ record: string }>('/admin/categories/options', { params: () => ({ record: record.value }) }),
        );
        expect(result.loading.value).toBe(true);
        await waitFor(() => expect(request).toHaveBeenCalledTimes(1));
        record.value = '2';
        await waitFor(() => expect(result.data.value).toEqual({ record: '2' }));
        expect(result.loading.value).toBe(false);
        expect(signals.map((signal) => signal.aborted)).toEqual([true, false]);
    });

    it('holds a failure, reads again on reload, and reads nothing without a URL', async () => {
        let online = false;
        const request = client(() => (online ? answer({ ok: true }) : Promise.reject(new Error('offline'))));
        const { result } = run(() => useJson<{ ok: boolean }>('/admin/categories/news/record-view'));
        await waitFor(() => expect(result.error.value).toBeInstanceOf(Error));
        online = true;
        result.reload();
        await waitFor(() => expect(result.data.value).toEqual({ ok: true }));
        expect(request).toHaveBeenCalledTimes(2);
        const { result: idle } = run(() => useJson(null));
        expect([idle.data.value, idle.loading.value]).toEqual([undefined, false]);
    });
});
