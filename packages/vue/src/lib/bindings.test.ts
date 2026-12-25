// @vitest-environment jsdom
import { RECORDS_CHANGED, type Component, type Filter, type FormStore } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { nextTick, ref } from 'vue';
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
