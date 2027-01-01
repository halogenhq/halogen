// @vitest-environment jsdom
import type { NavigationGroup, Panel } from '@halogenhq/core';
import { router } from '@inertiajs/svelte';
import { cleanup, screen } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import AppLayout from '@/layouts/app-layout.svelte';
import { english } from '@/test/catalog';
import { html } from '@/test/events';
import { page } from '@/test/page.svelte';
import { render } from '@/test/render';

// The newsroom's desk, with Categories under Posts.
function newsroom(): NavigationGroup[] {
    return [
        {
            label: 'Newsroom',
            items: [
                {
                    label: 'Posts',
                    url: '/admin/posts',
                    icon: 'newspaper',
                    activePattern: '/admin/posts*',
                    children: [{ label: 'Categories', url: '/admin/categories', activePattern: '/admin/categories*' }],
                },
                {
                    label: 'Comments',
                    url: '/admin/comments',
                    icon: 'message-square',
                    activePattern: '/admin/comments*',
                },
            ],
        },
    ];
}

const breadcrumbs = [{ title: 'Categories', href: '/admin/categories' }, { title: 'Edit' }];

function renderLayout(url: string, panel: Partial<Panel> = {}, props: Record<string, unknown> = {}) {
    page.url = url;
    page.props = {
        errors: {},
        ...props,
        panel: {
            path: '/admin',
            locale: 'en',
            catalogUrl: english,
            timezone: 'UTC',
            brandName: 'The Forge',
            loginField: 'email',
            navigation: newsroom(),
            sidebar: {},
            ...panel,
        },
        auth: { user: null },
    } as never;
    return render(AppLayout, { title: 'Categories', breadcrumbs, children: html('<p>Content</p>') });
}

beforeEach(() => {
    vi.spyOn(router, 'prefetch').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('what the layout draws of its props', () => {
    it('draws the heading in place of the title, the description and the actions', () => {
        renderLayout('/admin/posts');
        cleanup();
        const actions = html('<button>New post</button>');
        const children = html('<p>Content</p>');
        render(AppLayout, { title: 'Edit Rust', heading: 'Rust', description: 'A draft', actions, children });
        expect(screen.getByRole('heading', { level: 1, name: 'Rust' })).toBeTruthy();
        expect(screen.getByText('A draft')).toBeTruthy();
        expect(screen.getByRole('button', { name: 'New post' })).toBeTruthy();
        expect(document.title).toBe('Edit Rust · The Forge');
    });
});
