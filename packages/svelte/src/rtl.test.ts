// @vitest-environment jsdom
import { router } from '@inertiajs/svelte';
import { screen } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render, showPage } from '@/test/draw.svelte';
import { textOf } from '@/test/events';
import { part } from '@/test/parts';
import TextInputField from '@/components/fields/text-input.svelte';
import AppLayout from '@/layouts/app-layout.svelte';
import { catalogOf } from '@/test/catalog';

vi.mock('@inertiajs/svelte', async (original) => {
    const { page } = await import('@/test/page.svelte');
    return { ...(await original<typeof import('@inertiajs/svelte')>()), usePage: () => page };
});

vi.mock('@/components/table/data-table-scroll.svelte', () => import('@/test/children.svelte'));

// English's messages, with the direction that an Arabic or Hebrew catalog sets.
const catalogUrl = catalogOf({ 'layout.direction': 'rtl' });

beforeEach(() => {
    document.documentElement.dir = 'rtl';
    showPage('/admin/posts', {
        panel: {
            path: '/admin',
            locale: 'ar',
            catalogUrl,
            formattingLocale: 'en',
            timezone: 'UTC',
            brandName: 'The Forge',
            loginField: 'email',
            navigation: [
                {
                    label: 'Newsroom',
                    items: [{ label: 'Posts', url: '/admin/posts', activePattern: '/admin/posts*' }],
                },
            ],
            sidebar: {},
        },
        auth: { user: null },
    });
    vi.spyOn(router, 'prefetch').mockImplementation(() => {});
    vi.spyOn(router, 'get').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    document.documentElement.removeAttribute('dir');
});

describe('a right-to-left page', () => {
    it('docks the sidebar at the inline start, the right edge', async () => {
        await render(() => part(AppLayout, { title: 'Posts' }, part('p', null, 'Content')));
        const sidebar = screen.getByRole('complementary', { name: 'Sidebar' });
        expect(sidebar.closest('[data-side]')?.getAttribute('data-side')).toBe('right');
    });

    it("puts a form's prefix at the inline start and its suffix at the inline end", async () => {
        await render(() =>
            part(TextInputField, {
                component: { name: 'slug', label: 'Slug', required: false, prefix: '/posts/', suffix: '.html' },
                value: 'rust',
                onChange: () => {},
                id: 'slug',
                disabled: false,
            }),
        );
        const group = screen.getByLabelText('Slug').closest('[data-slot=input-group]')!;
        expect(textOf(group.querySelector('[data-align=inline-start]'))).toBe('/posts/');
        expect(textOf(group.querySelector('[data-align=inline-end]'))).toBe('.html');
    });
});
