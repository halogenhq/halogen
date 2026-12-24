// @vitest-environment jsdom
import type { Records, Resource, TableQuery } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { fireEvent, screen, within } from '@testing-library/vue';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { h, type SetupContext, type VNodeChild } from 'vue';
import { cleanup, render, showPage } from '@/test/draw';
import { page } from '@/test/page';
import messages from '@halogenhq/core/lang/en.json';
import { DataTable } from '@/components/table/data-table';
import TextInputField from '@/components/fields/text-input.vue';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { Button } from '@/components/patterns/button';
import { DialogDescription, DialogTitle } from '@/components/ui/dialog';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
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

type RenderScope = { props: Record<string, unknown>; children: () => VNodeChild };

const t = (key: keyof typeof messages) => messages[key];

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
    it('docks the sidebar at the inline start, the right edge, with a mirrored toggle', async () => {
        await render(() => h(AppLayout, { title: 'Posts' }, () => h('p', null, 'Content')));
        const sidebar = screen.getByRole('complementary', { name: 'Sidebar' });
        expect(sidebar.closest('[data-side]')?.getAttribute('data-side')).toBe('right');
        const toggle = within(screen.getByRole('banner')).getByRole('button', { name: 'Toggle sidebar' });
        expect(toggle.querySelector('svg')?.getAttribute('class')).toContain('rtl:rotate-180');
    });

    it("points a list's next page to the left, and its previous page to the right", async () => {
        const resource = {
            version: 1,
            slug: 'posts',
            modelLabel: 'post',
            pluralModelLabel: 'posts',
            navigationLabel: 'Posts',
            recordRouteKeyName: 'id',
            recordTitleAttribute: 'title',
            table: {
                columns: [{ component: 'TextColumn', name: 'title', label: 'Title', sortable: true }],
                filters: [],
                filtersLayout: 'dropdown',
                recordActions: [],
                toolbarActions: [],
                headerActions: [],
                paginationPageOptions: [1],
                defaultPaginationPageOption: 1,
            },
        } as unknown as Resource;
        const query: TableQuery = {
            search: null,
            searchColumns: {},
            sort: [],
            group: null,
            page: 2,
            cursor: null,
            perPage: 1,
            filters: {},
            tab: null,
        };
        const link = (page: number | null) => ({
            url: null,
            label: page ? String(page) : '...',
            page,
            active: page === 2,
        });
        const records = {
            data: [{ id: 2, title: 'Rust in production' }],
            current_page: 2,
            last_page: 3,
            per_page: 1,
            total: 3,
            from: 2,
            to: 2,
            links: [link(null), link(1), link(2), link(3), link(null)],
        } as unknown as Records;
        await render(() => h(DataTable, { resource, records, can: { 2: ['view'] }, query }));
        const pager = screen.getByRole('navigation', { name: t('table.pagination.label') });
        for (const name of [t('table.pagination.next'), t('table.pagination.previous')]) {
            const chevron = within(pager).getByRole('button', { name }).querySelector('svg');
            expect(chevron?.getAttribute('class'), name).toContain('rtl:rotate-180');
        }
        const header = screen.getByRole('columnheader', { name: /Title/ });
        expect(header.className).not.toMatch(/(^|\s)(text-left|text-right|pl-|pr-)/);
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

    it("places a modal's close button at its inline end", async () => {
        await render(() =>
            h(ResponsiveDialog, { open: true }, () =>
                h(ResponsiveDialogContent, null, () => [
                    h(DialogTitle, null, () => 'Publish'),
                    h(DialogDescription, null, () => 'The post goes live.'),
                ]),
            ),
        );
        const dialog = screen.getByRole('dialog', { name: 'Publish' });
        const close = within(dialog).getByRole('button', { name: t('layout.close') });
        expect(close.className).toContain('end-3');
        expect(close.className).not.toMatch(/(^|\s)right-/);
    });

    it("aligns a menu to its trigger's start, with its items' indicators at their inline end", async () => {
        await render(() =>
            h(DropdownMenu, null, () => [
                h(DropdownMenuTrigger, null, {
                    render: ({ props, children }: RenderScope) => h(Button, props, children),
                    default: () => 'Actions',
                }),
                h(DropdownMenuContent, null, () => h(DropdownMenuItem, null, () => 'Publish')),
            ]),
        );
        await fireEvent.click(screen.getByRole('button', { name: 'Actions' }));
        const menu = screen.getByRole('menu');
        expect(menu.getAttribute('data-align')).toBe('start');
        expect(within(menu).getByRole('menuitem', { name: 'Publish' }).className).not.toMatch(/(^|\s)(pl|pr)-/);
    });
});
