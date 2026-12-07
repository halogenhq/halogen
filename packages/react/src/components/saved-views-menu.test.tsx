// @vitest-environment jsdom
import type { SavedView, SavedViews, TableLayout } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import translations from '../../../../crates/halogen/resources/lang/en.json';
import { SavedViewsMenu } from '@/components/saved-views-menu';

const page = { url: '/admin/posts', props: { panel: { locale: 'en' }, translations } };

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => page,
}));

const layout: TableLayout = { columnVisibility: {}, columnOrder: [], pinned: [], columnSizing: {}, density: 'compact' };

const view = (id: string, name: string, query: string, changes: Partial<SavedView> = {}): SavedView => ({
    id,
    name,
    state: { query, layout: null },
    shared: false,
    isDefault: false,
    isOwn: true,
    ...changes,
});

const views: SavedViews = {
    views: [
        view('1', 'Drafts', 'filter%5Bstage%5D=draft', { isDefault: true }),
        view('2', "This week's tutorials", 'sort=-published_at', { isOwn: false, shared: true }),
    ],
    canShare: true,
};

beforeEach(() => {
    page.url = '/admin/posts';
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

async function open(props: Partial<Parameters<typeof SavedViewsMenu>[0]> = {}) {
    render(
        <SavedViewsMenu
            views={views}
            base="/admin/posts"
            layout={layout}
            onApply={() => {}}
            onLayout={() => {}}
            {...props}
        />,
    );
    await act(async () => fireEvent.click(screen.getByRole('button', { name: /^Views/ })));
}

describe('SavedViewsMenu', () => {
    it("applies a view's query and layout", async () => {
        const onApply = vi.fn();
        const onLayout = vi.fn();
        const laidOut = { ...layout, density: 'comfortable' as const };
        const withLayout = { ...views, views: [{ ...views.views[0], state: { query: 'tab=spam', layout: laidOut } }] };
        await open({ views: withLayout, onApply, onLayout });
        await act(async () => fireEvent.click(await screen.findByRole('menuitemradio', { name: /^Drafts/ })));
        expect(onApply).toHaveBeenCalledWith('/admin/posts?tab=spam');
        expect(onLayout).toHaveBeenCalledWith(laidOut);
    });

    it("names the view that the list shows, and offers its owner's changes", async () => {
        page.url = '/admin/posts?filter[stage]=draft&page=2';
        await open();
        expect(screen.getByRole('button', { name: 'Views: Drafts' })).toBeTruthy();
        expect(await screen.findByRole('menuitem', { name: 'Rename…' })).toBeTruthy();
        expect(screen.getByRole('menuitem', { name: 'Stop opening the list with this view' })).toBeTruthy();
        expect(screen.getByRole('menuitem', { name: 'Share with the team' })).toBeTruthy();
        expect(screen.queryByRole('menuitem', { name: 'Save a copy…' })).toBeNull();
    });

    it('lets others copy a shared view, but not change it', async () => {
        page.url = '/admin/posts?sort=-published_at';
        await open();
        expect(await screen.findByRole('menuitem', { name: 'Save a copy…' })).toBeTruthy();
        expect(screen.queryByRole('menuitem', { name: 'Rename…' })).toBeNull();
        expect(screen.queryByRole('menuitem', { name: 'Delete…' })).toBeNull();
    });

    it("saves the list's query, without its page, and layout as a view that reloads the views alone", async () => {
        page.url = '/admin/posts?search=rust&page=3';
        const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
        await open();
        await act(async () => fireEvent.click(await screen.findByRole('menuitem', { name: 'Save as a view…' })));
        fireEvent.input(await screen.findByRole('textbox', { name: 'Name' }), { target: { value: 'Rust' } });
        fireEvent.click(screen.getByRole('checkbox', { name: 'Share with the team' }));
        await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Save' })));
        expect(visit).toHaveBeenCalledWith(
            '/admin/posts/saved-views',
            expect.objectContaining({
                method: 'post',
                data: { name: 'Rust', isDefault: false, shared: true, query: 'search=rust', layout },
                only: ['savedViews'],
            }),
        );
    });
});
