// @vitest-environment jsdom
import type { SavedScreen, ScreenPartData, ScreenView as View, TableWidgetData } from '@halogenhq/core';
import { http, router, usePage } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import axe from 'axe-core';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { ScreenActions } from '@/components/screens/screen-actions';
import { ScreenOutput } from '@/components/screens/screen-output';
import { ScreenView } from '@/components/screens/screen-view';
import Show from '@/pages/Screens/Show';
import { english } from '@/test/catalog';

const titles = ['Rust in production', 'Lifetimes in practice', 'Async traits'];

// Two posts a page, which a search narrows.
function table(params: Record<string, unknown>): TableWidgetData {
    const page = Number(params.page ?? 1);
    const search = typeof params.search === 'string' ? params.search : '';
    const found = titles.filter((title) => title.includes(search));
    const shown = found.slice((page - 1) * 2, page * 2);
    return {
        resource: {
            slug: 'posts',
            modelLabel: 'post',
            pluralModelLabel: 'posts',
            navigationLabel: 'Posts',
            recordRouteKeyName: 'id',
            recordTitleAttribute: 'title',
            form: { columns: {}, components: [] },
            table: {
                columns: [{ component: 'TextColumn', name: 'title', label: 'Title', sortable: true, searchable: true }],
                filters: [],
                recordActions: [],
                toolbarActions: [],
                headerActions: [],
                searchable: true,
                paginationPageOptions: [2],
                tabs: [
                    { name: 'all', label: 'All' },
                    { name: 'needs_review', label: 'Needs a reviewer' },
                ],
            },
        },
        records: {
            data: shown.map((title) => ({ id: titles.indexOf(title) + 1, title })),
            current_page: page,
            from: 1,
            to: shown.length,
            per_page: 2,
            last_page: Math.ceil(found.length / 2),
            total: found.length,
            links: [],
        },
        can: {},
        recordActions: {},
        paginated: true,
        query: { search, searchColumns: {}, sort: [], filters: {}, tab: 'all', page, perPage: 2 },
    } as unknown as TableWidgetData;
}

const answers: Record<string, (params: Record<string, unknown>) => ScreenPartData> = {
    '/admin/screens/s1/0': () => ({
        type: 'stats',
        stats: { stats: [{ label: 'Waiting for a reviewer', value: 4 }] },
    }),
    '/admin/screens/s1/2': (params) => ({ type: 'table', table: table(params) }),
};

const request = vi.fn(
    async ({ url, method, params }: { url: string; method: string; params: Record<string, unknown> }) => {
        if (method !== 'get') return { data: JSON.stringify(saved) };
        const answer = answers[url];
        if (!answer) throw new Error(`No answer for ${url}`);
        return { data: JSON.stringify(answer(params ?? {})) };
    },
);

const view: View = {
    title: 'Review desk',
    url: '/admin/screens/s1',
    parts: [
        { type: 'stats', heading: 'Desk', width: 'half', dataUrl: '/admin/screens/s1/0' },
        {
            type: 'text',
            width: 'half',
            text: 'Four **wait**. ![chart](https://example.com/a.png) [elsewhere](https://example.com) [here](/admin/posts)',
        },
        {
            type: 'table',
            heading: 'To review',
            dataUrl: '/admin/screens/s1/2',
            listUrl: '/admin/posts?tab=needs_review',
        },
        { type: 'notice', text: "This part isn't available to you." },
    ],
};

const saved: SavedScreen = {
    id: 's1',
    title: 'Review desk',
    url: '/admin/screens/s1',
    updatedAt: '2026-12-17T08:00:00Z',
    isOwn: true,
    shared: false,
    pinned: false,
};

function onPage(component = 'Halogen/Dashboard', props: Record<string, unknown> = {}) {
    vi.mocked(usePage).mockReturnValue({
        component,
        url: '/admin',
        props: {
            panel: {
                path: '/admin',
                locale: 'en',
                formattingLocale: 'en',
                timezone: 'UTC',
                catalogUrl: english,
                assistant: {
                    conversationsUrl: '/admin/assistant/conversations',
                    screensUrl: '/admin/screens',
                    canShareScreens: true,
                },
            },
            auth: { user: { id: 1 } },
            ...props,
        },
    } as unknown as ReturnType<typeof usePage>);
}

beforeEach(() => {
    request.mockClear();
    vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
    onPage();
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('a screen', () => {
    it('draws each part by its type, at its width, with the data of its own URL', async () => {
        render(<ScreenView view={view} heading="h2" />);
        const desk = await screen.findByRole('region', { name: 'Desk' });
        expect(await within(desk).findByText('Waiting for a reviewer')).toBeTruthy();
        expect(within(desk).getByRole('heading', { level: 2, name: 'Desk' })).toBeTruthy();
        expect(desk.parentElement!.className).toContain('@2xl:col-span-3');
        expect(screen.getByText('wait').tagName).toBe('STRONG');
        expect(document.querySelector('img')).toBeNull();
        expect(screen.queryByRole('link', { name: 'elsewhere' })).toBeNull();
        expect(screen.getByRole('link', { name: 'here' }).getAttribute('href')).toBe('/admin/posts');
        expect(screen.getByText("This part isn't available to you.")).toBeTruthy();
        expect(request.mock.calls.map(([call]) => call.url).sort()).toEqual([
            '/admin/screens/s1/0',
            '/admin/screens/s1/2',
        ]);
    });

    it('pages a table in place, by its own URL, and opens the list with its query', async () => {
        const visit = vi.spyOn(router, 'get').mockImplementation(() => {});
        render(<ScreenView view={{ ...view, parts: [view.parts[2]] }} heading="h2" />);
        expect(await screen.findByRole('cell', { name: 'Rust in production' })).toBeTruthy();
        // The toolbar draws its actions in a row of their own on a narrow list, and beside the search on a wide one.
        for (const link of screen.getAllByRole('link', { name: 'Open the list' })) {
            expect(link.getAttribute('href')).toBe('/admin/posts?tab=needs_review');
        }
        fireEvent.click(screen.getByRole('button', { name: /Next/ }));
        expect(await screen.findByRole('cell', { name: 'Async traits' })).toBeTruthy();
        expect(request.mock.lastCall?.[0].url).toBe('/admin/screens/s1/2');
        expect(Number(request.mock.lastCall?.[0].params.page)).toBe(2);
        expect(visit).not.toHaveBeenCalled();
        // The part's query names its tab, so the list's tabs stay on the list.
        expect(screen.queryByRole('tablist')).toBeNull();
    });

    it('shows a part that failed to load with Try again, beside the others', async () => {
        request.mockImplementationOnce(async () => {
            throw new Error('down');
        });
        render(<ScreenView view={{ ...view, parts: [view.parts[0], view.parts[3]] }} heading="h2" />);
        const failed = await screen.findByRole('alert');
        expect(failed.textContent).toContain('This widget could not be loaded.');
        expect(screen.getByText("This part isn't available to you.")).toBeTruthy();
        fireEvent.click(within(failed).getByRole('button', { name: 'Try again' }));
        expect(await screen.findByText('Waiting for a reviewer')).toBeTruthy();
    });

    it('passes axe', async () => {
        render(
            <main>
                <ScreenView view={view} heading="h2" />
            </main>,
        );
        await screen.findByRole('cell', { name: 'Rust in production' });
        const { violations } = await axe.run(document.body, {
            runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22a', 'wcag22aa'] },
            rules: { 'color-contrast': { enabled: false } },
        });
        expect(violations.map(({ id, nodes }) => `${id}: ${nodes.map((node) => node.html).join(', ')}`)).toEqual([]);
    });
});

describe("a screen's page", () => {
    it('saves a screen of a conversation by its call, and opens the saved one', async () => {
        const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
        render(<ScreenActions source={{ conversationId: 'c1', toolCallId: 't1' }} />);
        fireEvent.click(screen.getByRole('button', { name: 'Save' }));
        await waitFor(() => expect(visit).toHaveBeenCalledWith('/admin/screens/s1'));
        expect(request.mock.lastCall?.[0]).toMatchObject({
            method: 'post',
            url: '/admin/screens',
            data: { source: { conversationId: 'c1', toolCallId: 't1' } },
        });
    });

    it("gives its owner the share, the pin, the title and the delete, and another user's a copy of it", async () => {
        const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
        const { unmount } = render(<ScreenActions saved={saved} />);
        fireEvent.click(screen.getByRole('button', { name: 'More' }));
        fireEvent.click(await screen.findByRole('menuitemcheckbox', { name: 'Pin to the sidebar' }));
        await waitFor(() => expect(reload).toHaveBeenCalled());
        expect(request.mock.lastCall?.[0]).toMatchObject({
            method: 'patch',
            url: '/admin/screens/s1',
            data: { pinned: true },
        });
        unmount();

        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        render(<ScreenActions saved={{ ...saved, isOwn: false, shared: true, owner: { id: 2, name: 'Grace' } }} />);
        expect(screen.getByRole('button', { name: 'Refresh' })).toBeTruthy();
        expect(screen.queryByRole('button', { name: 'More' })).toBeNull();
        expect(screen.queryByRole('button', { name: 'Save' })).toBeNull();
        fireEvent.click(screen.getByRole('button', { name: 'Save a copy' }));
        expect(post).toHaveBeenCalledWith('/admin/screens', { copy: 's1' }, expect.anything());
    });
});

describe("another user's screen", () => {
    it("says in its header that its words are its owner's, as saved, and its figures the viewer's", () => {
        const header = (shown: SavedScreen) => {
            const described = { ...view, description: 'What waits' };
            const [, props] = Show.layout({ view: described, saved: shown } as Parameters<typeof Show.layout>[0]);
            return render(<p>{props.description}</p>).container.textContent;
        };
        const shared = { ...saved, isOwn: false, shared: true };
        expect(header({ ...shared, owner: { id: 2, name: 'Grace' } })).toBe(
            'What waitsWritten by Grace, saved Dec 17, 2026. The figures show what you may see.',
        );
        cleanup();
        expect(header(shared)).toContain('Written by a former user, saved Dec 17, 2026.');
        cleanup();
        expect(header(saved)).toBe('What waits');
    });
});

describe('a screen in a conversation', () => {
    it('opens as a page and saves by its call', async () => {
        render(<ScreenOutput view={{ ...view, parts: [view.parts[3]] }} conversation="c1" toolCall="t1" />);
        expect(screen.getByRole('link', { name: 'Open as a page' }).getAttribute('href')).toBe('/admin/screens/s1');
        expect(screen.queryByRole('button', { name: /Replace/ })).toBeNull();
        fireEvent.click(screen.getByRole('button', { name: 'Save' }));
        expect(await screen.findByRole('button', { name: 'Screen saved' })).toBeTruthy();
        expect(request.mock.lastCall?.[0]).toMatchObject({
            method: 'post',
            data: { source: { conversationId: 'c1', toolCallId: 't1' } },
        });
    });

    it("replaces the parts of the user's screen whose page shows", async () => {
        const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
        onPage('Halogen/Screens/Show', { saved, view });
        render(<ScreenOutput view={{ ...view, parts: [view.parts[3]] }} conversation="c1" toolCall="t2" />);
        fireEvent.click(screen.getByRole('button', { name: 'Replace Review desk' }));
        await waitFor(() => expect(reload).toHaveBeenCalledWith({ only: ['saved', 'view'] }));
        expect(request.mock.lastCall?.[0]).toMatchObject({
            method: 'patch',
            url: '/admin/screens/s1',
            data: { source: { conversationId: 'c1', toolCallId: 't2' } },
        });
    });
});
