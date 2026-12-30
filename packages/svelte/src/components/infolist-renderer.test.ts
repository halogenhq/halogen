// @vitest-environment jsdom
import type { Component, Infolist } from '@halogenhq/core';
import { expect, it, vi } from 'vitest';
import InfolistRenderer from '@/components/infolist-renderer.svelte';
import { showPage } from '@/test/draw.svelte';
import { render } from '@/test/render';

vi.mock('@inertiajs/svelte', async (original) => {
    const { page } = await import('@/test/page.svelte');
    const { default: WhenVisible } = await import('@/test/when-visible.svelte');
    return { ...(await original<typeof import('@inertiajs/svelte')>()), usePage: () => page, WhenVisible };
});

it('asks for the entries of a lazy section when it shows', () => {
    showPage('/admin/posts/1');
    const children = [{ component: 'TextEntry', name: 'word_count', label: 'Words' }];
    const section = { component: 'Section', heading: 'Activity', lazy: 'activity', children } as Component;
    const infolist: Infolist = { columns: {}, components: [section] };
    const { container } = render(InfolistRenderer, { infolist, record: {}, entryUrls: {} });
    expect(container.querySelector('[data-loads="lazyEntries.activity"]')).toBeTruthy();
});
