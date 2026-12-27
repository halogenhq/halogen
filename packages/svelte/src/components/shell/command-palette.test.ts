// @vitest-environment jsdom
import { http } from '@inertiajs/core';
import { router } from '@inertiajs/svelte';
import { cleanup, screen } from '@testing-library/svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import CommandPalette from '@/components/shell/command-palette/command-palette.svelte';
import { english } from '@/test/catalog';
import { fireEvent } from '@/test/events';
import { page } from '@/test/page.svelte';
import { render } from '@/test/render';

const allResultsUrl = '/admin/posts?search=release';
const answers: Record<string, unknown> = {
    '/admin/global-search': [
        { resource: 'posts', label: 'posts', allResultsUrl, results: [{ title: 'Zig 1.0', url: '/admin/posts/7' }] },
    ],
    '/admin/saved-views': [
        {
            id: '1',
            name: 'Release notes to check',
            listLabel: 'Comments',
            listUrl: '/admin/comments',
            isOwn: true,
            state: { query: 'tab=spam', layout: null },
        },
    ],
};

beforeEach(() => vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] }));

afterEach(() => {
    cleanup();
    vi.runOnlyPendingTimers();
    vi.restoreAllMocks();
    vi.useRealTimers();
});

it("links a group's other matches and the user's saved views to their lists", async () => {
    Object.assign(page, { component: 'Halogen/Dashboard', url: '/admin' });
    page.props = {
        errors: {},
        panel: {
            path: '/admin',
            locale: 'en',
            catalogUrl: english,
            globalSearch: { debounce: 300, keyBindings: 'mod+k' },
            hasSavedViews: true,
        },
        auth: { user: { id: 1, name: 'Ada', email: null } },
    } as never;
    const request = vi.fn(async ({ url }: { url: string }) => ({ data: JSON.stringify(answers[url]) }));
    vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
    const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});

    const choose = async (name: RegExp) => {
        render(CommandPalette, { open: true, onShowShortcuts: () => {} });
        expect(request).not.toHaveBeenCalled();
        fireEvent.input(screen.getByRole('combobox'), 'release');
        await vi.advanceTimersByTimeAsync(300);
        // The records are what it counts, whatever leads to their list.
        expect(document.querySelector('[data-slot="command-status"]')?.textContent).toBe('1 result');
        fireEvent.click(screen.getByRole('option', { name }));
        await vi.advanceTimersByTimeAsync(300);
        cleanup();
        request.mockClear();
    };
    await choose(/^All results in posts$/);
    expect(visit).toHaveBeenLastCalledWith(allResultsUrl);
    await choose(/^Release notes to check/);
    expect(visit).toHaveBeenLastCalledWith('/admin/comments?tab=spam');
});
