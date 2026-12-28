// @vitest-environment jsdom
import type {
    McpScreen,
    SavedScreen,
    ScreenPartData,
    ScreenView as View,
    SelectOption,
    TableWidgetData,
} from '@halogenhq/core';
import { http, router } from '@inertiajs/svelte';
import { fireEvent, screen, within } from '@testing-library/svelte';
import { tick, type Snippet } from 'svelte';
import { cleanup, render, showPage } from '@/test/draw.svelte';
import { pathOf, textOf } from '@/test/events';
import { part } from '@/test/parts';
import axe from 'axe-core';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import McpScreenCard from '@/components/screens/mcp-screen.svelte';
import ScreenActions from '@/components/screens/screen-actions.svelte';
import ScreenOutput from '@/components/screens/screen-output.svelte';
import ScreenView from '@/components/screens/screen-view.svelte';
import { layout } from '@/pages/Screens/Show.svelte';
import Drawn from '@/test/drawn.svelte';
import { page } from '@/test/page.svelte';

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
                columns: [
                    {
                        component: 'TextColumn',
                        name: 'title',
                        label: 'Title',
                        sortable: true,
                        searchable: true,
                    },
                ],
                filters: [],
                recordActions: [],
                toolbarActions: [],
                headerActions: [],
                searchable: true,
                paginationPageOptions: [2],
                tabs: [
                    { name: 'all', label: 'All' },
                    { name: 'needs_review', label: 'No reviewer' },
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

// The same posts, which the model narrowed to the featured ones.
function featured(params: Record<string, unknown>): TableWidgetData {
    const data = table(params);
    data.resource.table.filters = [{ component: 'TernaryFilter', name: 'featured', label: 'Featured' }];
    data.resource.table.filtersLayout = 'dropdown';
    data.query.filters = { featured: '1' };
    return data;
}

// The same posts under a lens, whose filter the resource's own list may lack.
function lens(params: Record<string, unknown>): TableWidgetData {
    const data = table(params);
    data.resource.lens = 'stale';
    const relationship = { titleAttribute: 'name' };
    data.resource.table.filters = [
        {
            component: 'SelectFilter',
            name: 'author',
            label: 'Author',
            options: {},
            relationship,
            searchable: true,
        },
    ];
    data.resource.table.filtersLayout = 'dropdown';
    data.query.filters = { author: '8' };
    return data;
}

const answers: Record<string, (params: Record<string, unknown>) => ScreenPartData | SelectOption[]> = {
    '/admin/screens/s1/0': () => ({
        type: 'stats',
        stats: { stats: [{ label: 'Waiting for a reviewer', value: 4 }] },
    }),
    '/admin/screens/s1/2': (params) => ({ type: 'table', table: table(params) }),
    '/admin/screens/s1/4': (params) => ({ type: 'table', table: featured(params) }),
    '/admin/screens/s1/5': (params) => ({ type: 'table', table: lens(params) }),
    '/admin/posts/lenses/stale/filters/author/options': () => [{ value: '8', label: 'Lan' }],
};

const request = vi.fn(async ({ url, params }: { url: string; method: string; params: Record<string, unknown> }) => {
    const answer = answers[url];
    if (!answer) throw new Error(`No answer for ${url}`);
    return { data: JSON.stringify(answer(params ?? {})) };
});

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
        { type: 'notice', text: "You don't have access to this part" },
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

const assistant = {
    conversationsUrl: '/admin/assistant/conversations',
    screensUrl: '/admin/screens',
    canShareScreens: true,
};

function onPage(component = 'Halogen/Dashboard', props: Record<string, unknown> = {}, url = '/admin') {
    showPage(url, {
        auth: { user: { id: 1 } },
        ...props,
        panel: { path: '/admin', assistant, ...(props.panel as object) },
    });
    page.component = component;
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
        await render(() => part(ScreenView, { view, place: 'page' }));
        const desk = await screen.findByRole('region', { name: 'Desk' });
        expect(await within(desk).findByText('Waiting for a reviewer')).toBeTruthy();
        expect(within(desk).getByRole('heading', { level: 2, name: 'Desk' })).toBeTruthy();
        expect(desk.parentElement!.className).toContain('@2xl:col-span-3');
        expect(screen.getByText('wait').tagName).toBe('STRONG');
        expect(document.querySelector('img')).toBeNull();
        expect(screen.queryByRole('link', { name: 'elsewhere' })).toBeNull();
        expect(pathOf(screen.getByRole('link', { name: 'here' }))).toBe('/admin/posts');
        expect(screen.getByText("You don't have access to this part")).toBeTruthy();
        expect(request.mock.calls.map(([call]) => call.url).sort()).toEqual([
            '/admin/screens/s1/0',
            '/admin/screens/s1/2',
        ]);
    });

    it('names the record of a part under its heading, or in place of one', async () => {
        const { resource } = table({});
        const record = { id: 58, $title: 'Rust in production', title: 'Rust' };
        const infolist = { columns: {}, components: [] };
        answers['/admin/screens/s1/6'] = () =>
            ({
                type: 'record',
                record: { resource: { ...resource, infolist }, record, entryUrls: {} },
            }) as unknown as ScreenPartData;
        const shown = { type: 'record' as const, dataUrl: '/admin/screens/s1/6' };
        const parts = [shown, { ...shown, heading: 'In review' }];
        await render(() => part(ScreenView, { view: { ...view, parts }, place: 'page' }));
        const [named, headed] = [
            await screen.findByRole('region', { name: 'Rust in production' }),
            screen.getByRole('region', { name: 'In review' }),
        ];
        expect(within(named).getByRole('heading', { level: 2, name: 'Rust in production' })).toBeTruthy();
        expect(within(headed).getByRole('heading', { level: 2, name: 'In review' })).toBeTruthy();
        expect(await within(headed).findByText('Rust in production')).toBeTruthy();
    });

    it('pages a table in place, by its own URL, and opens the list with its query', async () => {
        const visit = vi.spyOn(router, 'get').mockImplementation(() => {});
        await render(() => part(ScreenView, { view: { ...view, parts: [view.parts[2]] }, place: 'page' }));
        expect(await screen.findByRole('rowheader', { name: 'Rust in production' })).toBeTruthy();
        // On the line of its heading, in the table's card.
        const link = screen.getByRole('link', { name: 'Open the list' });
        expect(link.getAttribute('href')).toBe('/admin/posts?tab=needs_review');
        const card = link.closest('[data-halogen-card]')!;
        expect(card.contains(screen.getByRole('heading', { name: 'To review' }))).toBe(true);
        expect(card.contains(screen.getByRole('table'))).toBe(true);
        await fireEvent.click(screen.getByRole('button', { name: /Next/ }));
        expect(await screen.findByRole('rowheader', { name: 'Async traits' })).toBeTruthy();
        expect(request.mock.lastCall?.[0].url).toBe('/admin/screens/s1/2');
        expect(Number(request.mock.lastCall?.[0].params.page)).toBe(2);
        expect(visit).not.toHaveBeenCalled();
        // The part's query names its tab, so the list's tabs stay on the list.
        expect(screen.queryByRole('tablist')).toBeNull();
    });

    it("names the choice of a lens's filter at the lens's address", async () => {
        const shown = { type: 'table' as const, heading: 'Stale', dataUrl: '/admin/screens/s1/5' };
        await render(() => part(ScreenView, { view: { ...view, parts: [shown] }, place: 'page' }));
        expect((await screen.findAllByText(/Lan/)).length).toBeGreaterThan(0);
        expect(request.mock.lastCall?.[0].url).toBe('/admin/posts/lenses/stale/filters/author/options');
    });

    it('names the pager of each table after its table, beside a page that has its own', async () => {
        const featured = { ...view.parts[2], heading: 'Featured', dataUrl: '/admin/screens/s1/4' };
        await render(() =>
            part('main', {}, [
                part('nav', { 'aria-label': 'Pagination' }),
                part(ScreenView, { view: { ...view, parts: [view.parts[2], featured] }, place: 'page' }),
            ]),
        );
        expect(await screen.findByRole('navigation', { name: 'Page through To review' })).toBeTruthy();
        expect(await screen.findByRole('navigation', { name: 'Page through Featured' })).toBeTruthy();
        const { violations } = await axe.run(document.body, { runOnly: ['landmark-unique'] });
        expect(violations).toEqual([]);
    });

    it('shows a part that failed to load with Try again, beside the others', async () => {
        request.mockImplementationOnce(async () => {
            throw new Error('down');
        });
        await render(() =>
            part(ScreenView, { view: { ...view, parts: [view.parts[0], view.parts[3]] }, place: 'page' }),
        );
        const failed = await screen.findByRole('alert');
        expect(textOf(failed)).toContain("Couldn't load this");
        expect(screen.getByText("You don't have access to this part")).toBeTruthy();
        await fireEvent.click(within(failed).getByRole('button', { name: 'Try again' }));
        expect(await screen.findByText('Waiting for a reviewer')).toBeTruthy();
    });

    it('passes axe', async () => {
        await render(() => part('main', {}, [part(ScreenView, { view, place: 'page' })]));
        await screen.findByRole('rowheader', { name: 'Rust in production' });
        const { violations } = await axe.run(document.body, {
            runOnly: {
                type: 'tag',
                values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22a', 'wcag22aa'],
            },
            rules: { 'color-contrast': { enabled: false } },
        });
        expect(violations.map(({ id, nodes }) => `${id}: ${nodes.map((node) => node.html).join(', ')}`)).toEqual([]);
    });
});

describe("a screen's page", () => {
    it('saves a screen of a conversation by its call, as a visit that opens the saved one', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        await render(() => part(ScreenActions, { source: { conversationId: 'c1', toolCallId: 't1' } }));
        await fireEvent.click(screen.getByRole('button', { name: 'Save' }));
        expect(post).toHaveBeenCalledWith(
            '/admin/screens',
            { source: { conversationId: 'c1', toolCallId: 't1' } },
            expect.anything(),
        );
    });

    it('lets a user who may no longer share a screen stop sharing it, and share none', async () => {
        const patch = vi.spyOn(router, 'patch').mockImplementation(() => {});
        onPage(undefined, { panel: { assistant: { ...assistant, canShareScreens: false } } });
        const { unmount } = await render(() => part(ScreenActions, { saved: { ...saved, shared: true } }));
        await fireEvent.click(screen.getByRole('button', { name: 'More' }));
        await fireEvent.click(await screen.findByRole('menuitemcheckbox', { name: 'Share with the team' }));
        expect(patch).toHaveBeenCalledWith('/admin/screens/s1', { shared: false }, expect.anything());
        unmount();

        await render(() => part(ScreenActions, { saved }));
        await fireEvent.click(screen.getByRole('button', { name: 'More' }));
        await screen.findByRole('menuitemcheckbox', { name: 'Pin to the sidebar' });
        expect(screen.queryByRole('menuitemcheckbox', { name: 'Share with the team' })).toBeNull();
    });

    it("gives its owner the share, the pin, the title and the delete, and another user's a copy of it", async () => {
        const patch = vi.spyOn(router, 'patch').mockImplementation(() => {});
        const { unmount } = await render(() => part(ScreenActions, { saved }));
        await fireEvent.click(screen.getByRole('button', { name: 'More' }));
        await fireEvent.click(await screen.findByRole('menuitemcheckbox', { name: 'Pin to the sidebar' }));
        expect(patch).toHaveBeenCalledWith('/admin/screens/s1', { pinned: true }, expect.anything());
        unmount();

        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        await render(() =>
            part(ScreenActions, {
                saved: { ...saved, isOwn: false, shared: true, owner: { id: 2, name: 'Grace' } },
            }),
        );
        expect(screen.queryByRole('button', { name: 'Save' })).toBeNull();
        await fireEvent.click(screen.getByRole('button', { name: 'Save a copy' }));
        expect(post).toHaveBeenCalledWith('/admin/screens', { copy: 's1' }, expect.anything());
        expect(screen.getByRole('button', { name: 'Refresh' })).toBeTruthy();
        expect(screen.queryByRole('button', { name: 'More' })).toBeNull();
    });
});

describe("another user's screen", () => {
    it("says in its header that its words are its owner's, as saved, and its figures the viewer's", async () => {
        const header = async (shown: SavedScreen) => {
            onPage('Halogen/Screens/Show', {
                view: { ...view, description: 'What waits' },
                saved: shown,
            });
            const [, props] = layout(page.props as unknown as Parameters<typeof layout>[0]) as [
                unknown,
                { description?: string | Snippet },
            ];
            const { container } = await render(() =>
                typeof props.description === 'string'
                    ? props.description
                    : part(Drawn, { snippet: props.description!, given: undefined }),
            );
            return textOf(container);
        };
        const shared = { ...saved, isOwn: false, shared: true };
        expect(await header({ ...shared, owner: { id: 2, name: 'Grace' } })).toBe(
            'What waits By Grace, saved Dec 17, 2026. You see only the data you have access to.',
        );
        cleanup();
        expect(await header(shared)).toContain('By a former user, saved Dec 17, 2026.');
        cleanup();
        expect(await header(saved)).toBe('What waits');
    });
});

describe('a screen in a conversation', () => {
    it('opens as a page and saves by its call', async () => {
        const post = vi
            .spyOn(router, 'post')
            .mockImplementation((_url, _data, options) => void options?.onSuccess?.({} as never));
        await render(() =>
            part(ScreenOutput, {
                view: { ...view, parts: [view.parts[3]] },
                conversation: 'c1',
                toolCall: 't1',
            }),
        );
        expect(pathOf(screen.getByRole('link', { name: 'Open as a page' }))).toBe('/admin/screens/s1');
        expect(screen.queryByRole('button', { name: /Replace/ })).toBeNull();
        await fireEvent.click(screen.getByRole('button', { name: 'Save' }));
        expect(await screen.findByRole('button', { name: 'Screen saved' })).toBeTruthy();
        expect(post).toHaveBeenCalledWith(
            '/admin/screens',
            { source: { conversationId: 'c1', toolCallId: 't1' } },
            expect.anything(),
        );
    });

    it("draws an answer's records as lines while its panel is narrow", async () => {
        const table = { ...view.parts[2], dataUrl: '/admin/screens/s1/4' };
        await render(() =>
            part(ScreenOutput, { view: { ...view, parts: [table] }, conversation: 'c1', toolCall: 't1' }),
        );
        const title = await screen.findByText('Rust in production');
        expect(title.closest('li')).toBeTruthy();
        await vi.dynamicImportSettled();
        await tick();
        expect(screen.queryByRole('table')).toBeNull();
        expect(screen.getByRole('button', { name: /Next/ })).toBeTruthy();
    });

    it("keeps a wide answer's table to its rows, sort and pages, and its page to the list's controls", async () => {
        vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(640);
        const table = { ...view.parts[2], dataUrl: '/admin/screens/s1/4' };
        await render(() =>
            part(ScreenOutput, { view: { ...view, parts: [table] }, conversation: 'c1', toolCall: 't1' }),
        );
        expect(await screen.findByRole('rowheader', { name: 'Rust in production' })).toBeTruthy();
        await vi.dynamicImportSettled();
        await tick();
        expect(screen.getByRole('columnheader', { name: 'Title' }).getAttribute('aria-sort')).toBe('none');
        expect(within(screen.getByRole('columnheader', { name: 'Title' })).getByRole('button')).toBeTruthy();
        expect(screen.getByRole('button', { name: /Next/ })).toBeTruthy();
        expect(screen.getByRole('link', { name: 'Open as a page' })).toBeTruthy();
        expect(screen.queryByRole('textbox', { name: 'Search' })).toBeNull();
        expect(screen.queryByRole('button', { name: 'Display' })).toBeNull();
        expect(screen.queryByRole('button', { name: /^Filters/ })).toBeNull();
        expect(screen.queryByRole('button', { name: 'Reset' })).toBeNull();
        expect(screen.queryByRole('link', { name: 'Open the list' })).toBeNull();
        // Under the answer's screen title, as the other parts' headings are, and below the panel's own heading.
        expect(screen.getByRole('heading', { name: 'To review' }).tagName).toBe('H5');
        cleanup();

        await render(() => part(ScreenView, { view: { ...view, parts: [table] }, place: 'page' }));
        expect(await screen.findByRole('rowheader', { name: 'Rust in production' })).toBeTruthy();
        await vi.dynamicImportSettled();
        await tick();
        expect(screen.getByRole('heading', { name: 'To review' }).tagName).toBe('H2');
        expect(screen.getByRole('textbox', { name: 'Search' })).toBeTruthy();
        expect(screen.getAllByRole('button', { name: 'Display' }).length).toBeGreaterThan(0);
        expect(screen.getByRole('button', { name: 'Reset' })).toBeTruthy();
        expect(screen.getByRole('link', { name: 'Open the list' })).toBeTruthy();
    });

    it('keeps its title alone while the page shows its screen, opened or saved', async () => {
        onPage('Halogen/Screens/Show', { source: { conversationId: 'c1', toolCallId: 't1' }, view });
        const { rerender } = await render(() => part(ScreenOutput, { view, conversation: 'c1', toolCall: 't1' }));
        const answer = screen.getByRole('region', { name: 'Review desk' });
        expect(within(answer).getByRole('heading', { name: 'Review desk' })).toBeTruthy();
        expect(within(answer).queryByRole('link', { name: 'Open as a page' })).toBeNull();
        expect(within(answer).queryByRole('button', { name: 'Save' })).toBeNull();
        expect(request).not.toHaveBeenCalled();
        await rerender(() => part(ScreenOutput, { view, conversation: 'c1', toolCall: 't2' }));
        expect(screen.getByRole('link', { name: 'Open as a page' })).toBeTruthy();

        vi.spyOn(router, 'post').mockImplementation(
            (_url, _data, options) => void options?.onSuccess?.({ url: '/admin/screens/s2' } as never),
        );
        await fireEvent.click(screen.getByRole('button', { name: 'Save' }));
        onPage(
            'Halogen/Screens/Show',
            { saved: { ...saved, id: 's2', url: '/admin/screens/s2' }, view },
            '/admin/screens/s2',
        );
        await rerender(() => part(ScreenOutput, { view, conversation: 'c1', toolCall: 't2' }));
        expect(screen.queryByRole('link', { name: 'Open as a page' })).toBeNull();
        expect(screen.getByRole('heading', { name: 'Review desk' })).toBeTruthy();
    });

    it('stays whole while the page that shows its screen lies under the panel', async () => {
        const width = vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
        onPage('Halogen/Screens/Show', { source: { conversationId: 'c1', toolCallId: 't1' }, view });
        await render(() => part(ScreenOutput, { view, conversation: 'c1', toolCall: 't1' }));
        expect(screen.getByRole('button', { name: 'Save' })).toBeTruthy();
        width.mockRestore();
    });

    it("replaces the parts of the user's screen whose page shows", async () => {
        const patch = vi.spyOn(router, 'patch').mockImplementation(() => {});
        onPage('Halogen/Screens/Show', { saved, view });
        await render(() =>
            part(ScreenOutput, {
                view: { ...view, parts: [view.parts[3]] },
                conversation: 'c1',
                toolCall: 't2',
            }),
        );
        await fireEvent.click(screen.getByRole('button', { name: 'Replace Review desk' }));
        expect(patch).toHaveBeenCalledWith(
            '/admin/screens/s1',
            { source: { conversationId: 'c1', toolCallId: 't2' } },
            expect.objectContaining({ preserveScroll: true }),
        );
    });
});

describe('a card in an AI client', () => {
    const still = table({});
    still.resource.table.columns = [
        {
            component: 'TextColumn',
            name: 'title',
            label: 'Title',
            sortable: false,
            searchable: false,
            toggleable: false,
        },
    ];
    still.paginated = false;
    const answer: McpScreen = {
        v: 'a1',
        readAt: '2026-12-17T08:00:00Z',
        panel: {
            brandName: 'Forge',
            url: '/admin',
            locale: 'en',
            formattingLocale: 'en',
            timezone: 'UTC',
        },
        screen: {
            title: 'To review',
            url: 'https://forge.test/admin/posts?tab=needs_review',
            parts: [{ type: 'table', dataUrl: '0' }],
        },
        data: { '0': { type: 'table', table: still } },
    };

    it('shows the records, how many there are, when they were read and one way to the panel', async () => {
        answers['0'] = () => ({ type: 'table', table: still });
        const { container } = await render(() => part(McpScreenCard, { answer, isStale: false }));
        expect(await screen.findByText('Rust in production')).toBeTruthy();
        expect(
            screen
                .getByRole('heading', { name: 'To review' })
                .closest('[data-slot="card-header"]')!
                .textContent!.replace(/\s/g, ''),
        ).toBe('Toreview1to2of3');
        expect(screen.getByText(/^As of Dec 17, 2026/)).toBeTruthy();
        expect(screen.queryAllByRole('button')).toEqual([]);
        expect(screen.getByRole('link', { name: 'Open in the panel' }).getAttribute('href')).toBe(answer.screen.url);
        expect((await axe.run(container, { rules: { region: { enabled: false } } })).violations).toEqual([]);
    });

    it("says a table's range beside its heading, once", async () => {
        answers['0'] = () => ({ type: 'table', table: still });
        answers['1'] = () => ({ type: 'stats', stats: { stats: [{ label: 'Waiting', value: 3 }] } });
        const parts = [{ type: 'table' as const, heading: 'No reviewer', dataUrl: '0' }];
        const stats = { type: 'stats' as const, dataUrl: '1' };
        const several: McpScreen = {
            ...answer,
            screen: { ...answer.screen, parts: [...parts, stats] },
            data: { ...answer.data, '1': { type: 'stats', stats: { stats: [] } } },
        };
        for (const shown of [several, { ...answer, screen: { ...answer.screen, parts } }]) {
            const { unmount } = await render(() => part(McpScreenCard, { answer: shown, isStale: false }));
            const heading = await screen.findByRole('heading', { name: 'No reviewer' });
            expect(heading.parentElement!.parentElement!.textContent!.replace(/\s/g, '')).toBe('Noreviewer1to2of3');
            expect(screen.getAllByText('1 to 2 of 3')).toHaveLength(1);
            unmount();
        }
    });

    it('of another build shows the way to the panel alone', async () => {
        await render(() => part(McpScreenCard, { answer, isStale: true }));
        expect(screen.queryByText('Rust in production')).toBeNull();
        expect(screen.getByText('Open in the panel')).toBeTruthy();
    });
});
