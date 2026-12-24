// @vitest-environment jsdom
import type { SavedView, SavedViews, TableLayout } from '@halogenhq/core';
import type { ComponentProps } from 'svelte';
import { router } from '@inertiajs/svelte';
import { fireEvent, screen, within } from '@testing-library/svelte';
import { cleanup, render } from '@/test/draw.svelte';
import { part } from '@/test/parts';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { SavedViewsMenu } from '@/components/table/saved-views-menu';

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

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

async function open(props: Partial<ComponentProps<typeof SavedViewsMenu>> = {}) {
    await render(() =>
        part(SavedViewsMenu, {
            views,
            shown: undefined,
            url: '/admin/posts',
            base: '/admin/posts',
            layout,
            onApply: () => {},
            onLayout: () => {},
            ...props,
        }),
    );
    await fireEvent.click(screen.getByRole('button', { name: /^Views/ }));
}

describe('SavedViewsMenu', () => {
    it('says that there is none in an empty state', async () => {
        await open({ views: { views: [], canShare: true } });
        const empty = screen.getByText('No saved views yet');
        expect(empty.closest('[data-halogen-empty-state]')).not.toBeNull();
    });

    it("applies a view's query and layout", async () => {
        const onApply = vi.fn();
        const onLayout = vi.fn();
        const laidOut = { ...layout, density: 'comfortable' as const };
        const withLayout = { ...views, views: [{ ...views.views[0], state: { query: 'tab=spam', layout: laidOut } }] };
        await open({ views: withLayout, onApply, onLayout });
        await fireEvent.click(await screen.findByRole('menuitemradio', { name: /^Drafts/ }));
        expect(onApply).toHaveBeenCalledWith('/admin/posts?tab=spam');
        expect(onLayout).toHaveBeenCalledWith(laidOut);
    });

    it("names the view that the list shows, and offers its owner's changes", async () => {
        await open({ shown: { view: views.views[0], isEdited: false } });
        expect(screen.getByRole('button', { name: 'Views: Drafts' })).toBeTruthy();
        expect(await screen.findByRole('menuitem', { name: 'Rename…' })).toBeTruthy();
        expect(screen.getByRole('menuitem', { name: 'Remove default' })).toBeTruthy();
        expect(screen.getByRole('menuitem', { name: 'Share with the team' })).toBeTruthy();
        expect(screen.queryByRole('menuitem', { name: 'Save a copy…' })).toBeNull();
    });

    it('marks a view that the list has changed since, which its name opens again', async () => {
        const onApply = vi.fn();
        await open({ shown: { view: views.views[0], isEdited: true }, onApply });
        const trigger = screen.getByRole('button', { name: 'Views: Drafts, Edited' });
        expect(within(trigger).getByText('Edited')).not.toBeNull();
        const drafts = await screen.findByRole('menuitemradio', { name: /^Drafts/ });
        expect(drafts.getAttribute('aria-checked')).toBe('false');
        await fireEvent.click(drafts);
        expect(onApply).toHaveBeenCalledOnce();
    });

    it('lets others copy a shared view, but not change it', async () => {
        await open({ shown: { view: views.views[1], isEdited: false } });
        expect(await screen.findByRole('menuitem', { name: 'Save a copy…' })).toBeTruthy();
        expect(screen.queryByRole('menuitem', { name: 'Rename…' })).toBeNull();
        expect(screen.queryByRole('menuitem', { name: 'Delete…' })).toBeNull();
    });

    it("saves the list's query, without its page, and layout as a view that reloads the views alone", async () => {
        const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
        await open({ url: '/admin/posts?search=rust&page=3' });
        await fireEvent.click(await screen.findByRole('menuitem', { name: 'Save view…' }));
        await fireEvent.input(await screen.findByRole('textbox', { name: 'Name' }), { target: { value: 'Rust' } });
        await fireEvent.click(screen.getByRole('checkbox', { name: 'Share with the team' }));
        await fireEvent.click(screen.getByRole('button', { name: 'Save' }));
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
