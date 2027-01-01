// @vitest-environment jsdom
import { router } from '@inertiajs/vue3';
import { screen } from '@testing-library/vue';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { h, type SetupContext } from 'vue';
import { cleanup, render, showPage } from '@/test/draw';
import { page } from '@/test/page';
import TextInputField from '@/components/fields/text-input.vue';
import AppLayout from '@/layouts/app-layout.vue';
import { catalogOf } from '@/test/catalog';

vi.mock('@inertiajs/vue3', async (original) => ({
    ...(await original<typeof import('@inertiajs/vue3')>()),
    usePage: () => page,
    Head: () => null,
}));

vi.mock('@/components/table/data-table-scroll.vue', () => ({
    default: (_: object, { slots }: SetupContext) => h('div', slots.default?.()),
}));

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
        await render(() => h(AppLayout, { title: 'Posts' }, () => h('p', null, 'Content')));
        const sidebar = screen.getByRole('complementary', { name: 'Sidebar' });
        expect(sidebar.closest('[data-side]')?.getAttribute('data-side')).toBe('right');
    });

    it("puts a form's prefix at the inline start and its suffix at the inline end", async () => {
        await render(() =>
            h(TextInputField, {
                component: { name: 'slug', label: 'Slug', required: false, prefix: '/posts/', suffix: '.html' },
                value: 'rust',
                onChange: () => {},
                id: 'slug',
                disabled: false,
            }),
        );
        const group = screen.getByLabelText('Slug').closest('[data-slot=input-group]')!;
        expect(group.querySelector('[data-align=inline-start]')?.textContent).toBe('/posts/');
        expect(group.querySelector('[data-align=inline-end]')?.textContent).toBe('.html');
    });
});
