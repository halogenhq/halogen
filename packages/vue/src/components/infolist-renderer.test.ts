// @vitest-environment jsdom
import type { Component, Infolist } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { h, type SetupContext } from 'vue';
import { cleanup, render } from '@/test/draw';
import InfolistRenderer from '@/components/infolist-renderer.vue';
import { english } from '@/test/catalog';

// `<WhenVisible>` reads the page itself, so it stands in as the placeholders it shows, marked with the prop it loads.
vi.mock('@inertiajs/vue3', async (original) => ({
    ...(await original<typeof import('@inertiajs/vue3')>()),
    usePage: () => ({ props: { panel: { locale: 'en', catalogUrl: english } } }),
    WhenVisible: ({ data }: { data: string }, { slots }: SetupContext) =>
        h('div', { 'data-loads': data }, slots.fallback?.()),
}));

const entry = (name: string, label: string, extra = {}) => ({ component: 'TextEntry', name, label, ...extra });

const infolist: Infolist = {
    columns: { sm: 2 },
    components: [
        entry('title', 'Title'),
        entry('secret', 'Secret', { hiddenOn: ['view'] }),
        {
            component: 'Section',
            heading: 'Activity',
            lazy: 'activity',
            children: [entry('word_count', 'Words')],
        },
        {
            component: 'Tabs',
            children: [{ component: 'Tab', key: 'more', label: 'More', children: [entry('slug', 'Slug')] }],
        },
    ] as Component[],
};

beforeEach(() => {
    vi.spyOn(router, 'replace').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('InfolistRenderer', () => {
    it('asks for the entries of a lazy section when it shows', async () => {
        const { container } = await render(() =>
            h(InfolistRenderer, { infolist, record: { title: 'Hello' }, entryUrls: {} }),
        );
        expect(container.querySelector('[data-loads="lazyEntries.activity"]')).toBeTruthy();
    });
});
