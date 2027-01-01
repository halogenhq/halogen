// @vitest-environment jsdom
import type { Page, SharedPageProps } from '@inertiajs/core';
import { router } from '@inertiajs/vue3';
import { screen } from '@testing-library/vue';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { h, nextTick } from 'vue';
import { cleanup, render } from '@/test/draw';
import AppLayout from '@/layouts/app-layout.vue';
import { english } from '@/test/catalog';
import { page as shown } from '@/test/page';
import { takeUpdates } from '@/test/updates';

vi.mock('@inertiajs/vue3', async (original) => ({
    ...(await original<typeof import('@inertiajs/vue3')>()),
    usePage: () => shown,
    Head: () => null,
}));

// Its code, which nothing loads until the user reaches for the assistant.
const assistant = vi.hoisted(() => ({ loaded: false }));
vi.mock('@/components/assistant/assistant/assistant.vue', () => {
    assistant.loaded = true;
    return { default: () => null };
});

// Every link of the sidebar, its brand's and its user menu's included, draws through one of the two.
vi.mock('@/components/ui/sidebar', async (original) => {
    const actual = await original<typeof import('@/components/ui/sidebar')>();
    const { counted } = await import('@/test/updates');
    return {
        ...actual,
        SidebarMenuButton: counted(actual.SidebarMenuButton),
        SidebarMenuSubButton: counted(actual.SidebarMenuSubButton),
    };
});

const item = (label: string, children?: unknown[]) => {
    const url = `/admin/${label.toLowerCase()}`;
    return { label, url, activePattern: `${url}*`, children };
};

const page = {
    component: 'Halogen/Resources/Index',
    url: '/admin/posts',
    version: null,
    props: {
        panel: {
            path: '/admin',
            locale: 'en',
            catalogUrl: english,
            formattingLocale: 'en',
            timezone: 'UTC',
            brandName: 'The Forge',
            loginField: 'email',
            sidebar: {},
            userMenu: { position: 'sidebar' },
            hasNavigationBadges: true,
            navigation: [
                { label: 'Newsroom', items: [item('Posts', [item('Categories')]), item('Comments'), item('Tags')] },
            ],
        },
        auth: { user: { id: 1, name: 'Linh Tran', email: 'linh@example.com' } },
        navigationBadges: { '/admin/posts': { label: '3' }, '/admin/comments': { label: '12' } },
    },
} as unknown as Page<SharedPageProps>;

const layout = () => h(AppLayout, { title: 'The desk', breadcrumbs: [{ title: 'The desk' }] }, () => h('p', 'Content'));

// An answer's page: a reload keeps the props that it didn't ask for as they are, and a visit's come anew as JSON.
function land(next: Page<SharedPageProps>) {
    Object.assign(shown, next);
    return nextTick();
}
const reload = (props: object) => land({ ...page, props: { ...page.props, ...props } });
const visit = (next: Page<SharedPageProps>) => land(JSON.parse(JSON.stringify(next)));

beforeEach(() => {
    // Wide enough for the sidebar to start open.
    vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(1440);
    vi.spyOn(router, 'prefetch').mockImplementation(() => {});
    vi.spyOn(router, 'reload').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe("the shell's renders", () => {
    it('leave the links alone as a badge response changes a count', async () => {
        await land(page);
        await render(layout);
        expect(takeUpdates()).toEqual(expect.arrayContaining(['/admin', '/admin/categories', '/admin/tags', 'menu']));
        await reload({
            navigationBadges: { '/admin/posts': { label: '4' }, '/admin/comments': { label: '12' } },
        });
        expect(screen.getByRole('link', { name: 'Posts' }).getAttribute('aria-describedby')).toBeTruthy();
        expect(screen.getByText('4')).toBeTruthy();
        expect(takeUpdates()).toEqual([]);
    });

    it('are none on a visit to the same page, and the items it leaves and opens on another', async () => {
        await land(page);
        await render(layout);
        takeUpdates();
        await visit(page);
        expect(takeUpdates()).toEqual([]);
        await visit({ ...page, url: '/admin/tags' });
        expect(screen.getByRole('link', { name: 'Tags' }).getAttribute('aria-current')).toBe('page');
        expect(takeUpdates()).toEqual(['/admin/posts', '/admin/tags']);
    });

    it('are the same with an assistant that nobody opened, which loads none of its code', async () => {
        const panel = { ...page.props.panel, assistant: { conversationsUrl: '/admin/assistant/conversations' } };
        const withAssistant = { ...page, props: { ...page.props, panel } } as Page<SharedPageProps>;
        await land(withAssistant);
        await render(layout);
        expect(screen.getByRole('button', { name: 'Open the assistant' })).toBeTruthy();
        takeUpdates();
        await visit(withAssistant);
        expect(takeUpdates()).toEqual([]);
        await visit({ ...withAssistant, url: '/admin/tags' });
        expect(takeUpdates()).toEqual(['/admin/posts', '/admin/tags']);
        expect(assistant.loaded).toBe(false);
    });
});
