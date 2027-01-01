// @vitest-environment jsdom
import { router, usePage } from '@inertiajs/react';
import { cleanup, render, screen } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { TextInputField } from '@/components/fields/text-input';
import AppLayout from '@/layouts/app-layout';
import { catalogOf } from '@/test/catalog';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(),
    Head: () => null,
}));

vi.mock('@/components/table/data-table-scroll', () => ({
    DataTableScroll: ({ children }: { children: ReactNode }) => <div>{children}</div>,
}));

// English's messages, with the direction that an Arabic or Hebrew catalog sets.
const catalogUrl = catalogOf({ 'layout.direction': 'rtl' });

beforeEach(() => {
    document.documentElement.dir = 'rtl';
    vi.mocked(usePage).mockReturnValue({
        url: '/admin/posts',
        flash: {},
        props: {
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
        },
    } as unknown as ReturnType<typeof usePage>);
    vi.spyOn(router, 'prefetch').mockImplementation(() => {});
    vi.spyOn(router, 'get').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    document.documentElement.removeAttribute('dir');
});

describe('a right-to-left page', () => {
    it('docks the sidebar at the inline start, the right edge', () => {
        render(
            <AppLayout title="Posts">
                <p>Content</p>
            </AppLayout>,
        );
        const sidebar = screen.getByRole('complementary', { name: 'Sidebar' });
        expect(sidebar.closest('[data-side]')?.getAttribute('data-side')).toBe('right');
    });

    it("puts a form's prefix at the inline start and its suffix at the inline end", () => {
        render(
            <TextInputField
                component={{ name: 'slug', label: 'Slug', required: false, prefix: '/posts/', suffix: '.html' }}
                value="rust"
                onChange={() => {}}
                id="slug"
                disabled={false}
            />,
        );
        const group = screen.getByLabelText('Slug').closest('[data-slot=input-group]')!;
        expect(group.querySelector('[data-align=inline-start]')?.textContent).toBe('/posts/');
        expect(group.querySelector('[data-align=inline-end]')?.textContent).toBe('.html');
    });
});
