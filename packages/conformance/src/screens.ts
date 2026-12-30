import type { SavedScreen, ScreenView } from '@halogenhq/core';
import { HttpNetworkError } from '@inertiajs/core';
import { screen, waitFor, within } from '@testing-library/dom';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { answer, assistantPage, call, conversationsUrl, question } from './assistant-page';
import { click, find, get, type } from './harness';
import { posts } from './posts';
import type { Mount } from './scene';

const screensUrl = '/admin/screens';
const titles = ['Rust in production', 'Lifetimes in practice', 'Async traits'];

type Params = Record<string, unknown>;

// Two posts a page, in the table that `over` changes.
function table(params: Params, over: object = {}, query: object = {}, resource: object = {}) {
    const page = Number(params.page ?? 1);
    const shown = titles.slice((page - 1) * 2, page * 2);
    return {
        type: 'table',
        table: {
            resource: {
                ...posts,
                table: {
                    ...posts.table,
                    columns: posts.table.columns.slice(0, 1),
                    searchable: true,
                    paginationPageOptions: [2],
                    tabs: [
                        { name: 'all', label: 'All' },
                        { name: 'needs_review', label: 'No reviewer' },
                    ],
                    ...over,
                },
                ...resource,
            },
            records: {
                data: shown.map((title) => ({ id: titles.indexOf(title) + 1, title })),
                current_page: page,
                from: 1,
                to: shown.length,
                per_page: 2,
                last_page: 2,
                total: titles.length,
                links: [],
            },
            can: {},
            recordActions: {},
            paginated: true,
            query: { search: '', searchColumns: {}, sort: [], filters: {}, tab: 'all', page, perPage: 2, ...query },
        },
    };
}

const relationship = { titleAttribute: 'name' };
const author = { component: 'SelectFilter', name: 'author', label: 'Author', options: {}, relationship };
const featured = { component: 'TernaryFilter', name: 'featured', label: 'Featured' };

// What each part's own URL answers.
const parts: Record<string, (params: Params) => unknown> = {
    '/admin/screens/s1/stats': () => ({
        type: 'stats',
        stats: { stats: [{ label: 'Waiting for a reviewer', value: 4 }] },
    }),
    '/admin/screens/s1/table': (params) => table(params),
    '/admin/screens/s1/featured': (params) => table(params, { filters: [featured] }, { filters: { featured: '1' } }),
    '/admin/screens/s1/lens': (params) =>
        table(params, { filters: [{ ...author, searchable: true }] }, { filters: { author: '8' } }, { lens: 'stale' }),
    '/admin/screens/s1/record': () => ({
        type: 'record',
        record: {
            resource: { ...posts, infolist: { columns: {}, components: [] } },
            record: { id: 58, $title: 'Rust in production', title: 'Rust' },
            entryUrls: {},
        },
    }),
    '/admin/posts/lenses/stale/filters/author/options': () => [{ value: '8', label: 'Lan' }],
};

const stats = { type: 'stats', heading: 'Desk', width: 'half', dataUrl: '/admin/screens/s1/stats' } as const;
const words = {
    type: 'text',
    width: 'half',
    text: 'Four **wait**. ![chart](https://example.com/a.png) [elsewhere](https://example.com) [here](/admin/posts)',
} as const;
const review = {
    type: 'table',
    heading: 'To review',
    dataUrl: '/admin/screens/s1/table',
    listUrl: '/admin/posts?tab=needs_review',
} as const;
const starred = { ...review, heading: 'Starred', dataUrl: '/admin/screens/s1/featured' } as const;
const notice = { type: 'notice', text: "You don't have access to this part" } as const;

const desk = (...parts: ScreenView['parts']): ScreenView => ({ title: 'Review desk', url: `${screensUrl}/s1`, parts });
const saved: SavedScreen = {
    id: 's1',
    title: 'Review desk',
    url: `${screensUrl}/s1`,
    updatedAt: '2026-12-17T08:00:00Z',
    isOwn: true,
    shared: false,
    pinned: false,
};
const source = { conversationId: 'c1', toolCallId: 't1' };

// Registers a Vitest test for the screens that the assistant builds: a screen's page, and a screen in the conversation.
export function screens(mount: Mount): void {
    describe('a screen of the assistant', { timeout: 20_000 }, () => {
        const scene = assistantPage(mount);
        const { visits, requests, answers } = scene;
        const written = () => visits.map(({ method, path, data }) => [method, path, data]);
        const asked = () => requests.map(({ url }) => url).filter((url) => !url.startsWith(conversationsUrl));
        const draw = ({ url, params }: { url: string; params?: unknown }) => {
            const part = parts[url];
            if (!part) throw new Error(`No answer for ${url}`);
            return part((params ?? {}) as Params);
        };
        beforeEach(() => answers(draw));

        const assistant = { screensUrl, canShareScreens: true };
        const onPage = (view: ScreenView, props: object, url: string = `${screensUrl}/s1`) => ({
            component: 'Halogen/Screens/Show' as const,
            url,
            props: { view, ...props },
        });

        describe('on a page', () => {
            const show = (view: ScreenView, props: object = { saved }, over: object = {}) =>
                scene.show(onPage(view, props), { ...assistant, ...over });
            const menu = async () => click(await get('button', 'More'));

            it('draws each part by its type, with the data of its own URL', async () => {
                await show(desk(stats, words, review, notice));
                const region = within(await get('region', 'Desk'));
                await region.findByText('Waiting for a reviewer');
                region.getByRole('heading', { level: 2, name: 'Desk' });
                await get('rowheader', 'Rust in production');
                expect(screen.getByText('wait').tagName).toBe('STRONG');
                expect(document.querySelector('main img')).toBeNull();
                expect(screen.queryByRole('link', { name: 'elsewhere' })).toBeNull();
                expect(screen.getByRole<HTMLAnchorElement>('link', { name: 'here' }).pathname).toBe('/admin/posts');
                screen.getByText("You don't have access to this part");
                expect(asked().sort()).toEqual(['/admin/screens/s1/stats', '/admin/screens/s1/table']);
                await scene.audit();
            });

            it('names the record of a part under its heading, or in place of one', async () => {
                const record = { type: 'record', dataUrl: '/admin/screens/s1/record' } as const;
                await show(desk(record, { ...record, heading: 'In review' }));
                const named = within(await get('region', 'Rust in production'));
                named.getByRole('heading', { level: 2, name: 'Rust in production' });
                const headed = within(await get('region', 'In review'));
                headed.getByRole('heading', { level: 2, name: 'In review' });
                await headed.findByText('Rust in production');
            });

            it('pages a table in place, by its own URL, and opens its list with its query', async () => {
                await show(desk(review, starred));
                await find({ role: 'rowheader', name: 'Rust in production' });
                const [link] = screen.getAllByRole('link', { name: 'Open the list' });
                expect(link.getAttribute('href')).toMatch(/\/admin\/posts\?tab=needs_review$/);
                await get('navigation', 'Page through Starred');
                const pager = within(await get('navigation', 'Page through To review'));
                await click(pager.getByRole('button', { name: /Next/ }));
                await get('rowheader', 'Async traits');
                const { url, params } = requests.at(-1)!;
                expect([url, Number((params as Params).page)]).toEqual(['/admin/screens/s1/table', 2]);
                expect(visits).toEqual([]);
                // The part's query names its tab, so the list's tabs stay on the list.
                expect(screen.queryByRole('tablist')).toBeNull();
            });

            it("names the choice of a lens's filter at the lens's address", async () => {
                await show(desk({ ...review, dataUrl: '/admin/screens/s1/lens' }));
                await screen.findAllByText(/Lan/, undefined, { timeout: 5000 });
                expect(asked().at(-1)).toBe('/admin/posts/lenses/stale/filters/author/options');
            });

            it('offers to load a part again that failed, beside the others', async () => {
                answers(({ url }) => {
                    throw new HttpNetworkError('Network error', url);
                });
                await show(desk(stats, notice));
                const [said] = await find({ text: "Couldn't load this" });
                const failed = said.closest<HTMLElement>('[role="alert"]')!;
                screen.getByText("You don't have access to this part");
                answers(draw);
                await click(within(failed).getByRole('button', { name: 'Try again' }));
                await find({ text: 'Waiting for a reviewer' });
            });

            it('saves one of a conversation by its call', async () => {
                await show(desk(notice), { source });
                expect(screen.queryByRole('button', { name: 'More' })).toBeNull();
                await click(await get('button', 'Save'));
                expect(written()).toEqual([['post', screensUrl, { source }]]);
            });

            it('gives its owner the pin, the share, the title and the delete', async () => {
                await show(desk(notice));
                await menu();
                await click(await get('menuitemcheckbox', 'Pin to the sidebar'));
                await click(await get('menuitemcheckbox', 'Share with the team'));
                await click(await get('menuitem', 'Rename'));
                const dialog = within(await get('dialog', 'Rename'));
                await type(dialog.getByRole('textbox', { name: 'Title' }), 'Morning desk');
                await click(dialog.getByRole('button', { name: 'Rename' }));
                const own = [
                    ['patch', saved.url, { pinned: true }],
                    ['patch', saved.url, { shared: true }],
                    ['patch', saved.url, { title: 'Morning desk' }],
                ];
                await waitFor(() => expect(written()).toEqual(own));
                await show(desk(notice));
                await menu();
                await click(await get('menuitem', 'Delete'));
                const confirm = within(await get('alertdialog', 'Delete Review desk?'));
                expect(visits).toHaveLength(3);
                await click(confirm.getByRole('button', { name: 'Delete' }));
                await waitFor(() => expect(written()[3].slice(0, 2)).toEqual(['delete', saved.url]));
            });

            it('lets a user who may no longer share it stop sharing it, and share none', async () => {
                await show(desk(notice), { saved: { ...saved, shared: true } }, { canShareScreens: false });
                await menu();
                await click(await get('menuitemcheckbox', 'Share with the team'));
                expect(written()).toEqual([['patch', saved.url, { shared: false }]]);
                await show(desk(notice), { saved }, { canShareScreens: false });
                await menu();
                await get('menuitemcheckbox', 'Pin to the sidebar');
                expect(screen.queryByRole('menuitemcheckbox', { name: 'Share with the team' })).toBeNull();
            });

            it("offers a copy of another user's, and says whose its words are", async () => {
                const view = { ...desk(notice), description: 'What waits' };
                const shared = { ...saved, isOwn: false, shared: true };
                await show(view, { saved: { ...shared, owner: { id: 2, name: 'Grace' } } });
                await find({ text: 'By Grace, saved Dec 17, 2026. You see only the data you have access to.' });
                screen.getByText(/What waits/);
                await get('button', 'Refresh');
                expect(screen.queryByRole('button', { name: 'More' })).toBeNull();
                await click(await get('button', 'Save a copy'));
                expect(written()).toEqual([['post', screensUrl, { copy: 's1' }]]);
                await show(view, { saved: shared });
                await screen.findByText(/^By a former user, saved Dec 17, 2026\./);
                await show(view);
                await find({ text: 'What waits' });
                expect(screen.queryByText(/^By /)).toBeNull();
            });
        });

        describe('in the conversation', () => {
            const reopen = async (view: ScreenView, shown?: Parameters<typeof scene.open>[0], toolCallId = 't1') => {
                const step = call({ toolCallId, toolName: 'show-screen', output: { screen: view } });
                const messages = [question('What waits?'), answer('completed', step)];
                const thread = await scene.reopen(messages, shown, assistant, draw);
                await thread.findByRole('region', { name: view.title }, { timeout: 5000 });
                return thread;
            };
            const wide = () => vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(640);

            it('opens as a page and saves by its call', async () => {
                const thread = await reopen(desk(notice));
                thread.getByRole('button', { name: 'Showed a screen' });
                const link = thread.getByRole<HTMLAnchorElement>('link', { name: 'Open as a page' });
                expect(link.pathname).toBe('/admin/screens/s1');
                expect(thread.queryByRole('button', { name: /Replace/ })).toBeNull();
                await click(thread.getByRole('button', { name: 'Save' }));
                expect(written()).toEqual([['post', screensUrl, { source }]]);
                void visits[0].options.onSuccess?.({ url: '/admin/screens/s2' } as never);
                await thread.findByRole('button', { name: 'Screen saved' });
            });

            it('draws its records as lines while the panel is narrow', async () => {
                const thread = await reopen(desk(starred));
                const title = await thread.findByText('Rust in production', undefined, { timeout: 5000 });
                expect(title.closest('li')).not.toBeNull();
                expect(thread.queryByRole('table')).toBeNull();
                await thread.findByRole('button', { name: /Next/ });
                await scene.audit();
            });

            it("keeps a wide table to its rows, sort and pages, and its page to the list's controls", async () => {
                const width = wide();
                const thread = await reopen(desk(starred));
                await thread.findByRole('rowheader', { name: 'Rust in production' }, { timeout: 5000 });
                const column = thread.getByRole('columnheader', { name: 'Title' });
                expect(column.getAttribute('aria-sort')).toBe('none');
                within(column).getByRole('button');
                await thread.findByRole('button', { name: /Next/ });
                // Under the title of the screen, as the other parts' headings are.
                thread.getByRole('heading', { level: 5, name: 'Starred' });
                expect(thread.queryByRole('textbox', { name: 'Search' })).toBeNull();
                expect(thread.queryByRole('button', { name: /^(Display|Filters|Reset)/ })).toBeNull();
                expect(thread.queryByRole('link', { name: 'Open the list' })).toBeNull();
                await scene.show(onPage(desk(starred), { saved }), assistant);
                await get('rowheader', 'Rust in production');
                await get('heading', 'Starred');
                await get('textbox', 'Search');
                await get('button', 'Display');
                await get('button', 'Reset');
                await get('link', 'Open the list');
                width.mockRestore();
            });

            it('keeps its title alone while the page beside it shows it', async () => {
                const view = desk(notice);
                const thread = await reopen(view, onPage(view, { source }));
                thread.getByRole('heading', { name: 'Review desk' });
                expect(thread.queryByRole('link', { name: 'Open as a page' })).toBeNull();
                expect(thread.queryByRole('button', { name: 'Save' })).toBeNull();
                const another = await reopen(view, onPage(view, { source }), 't2');
                another.getByRole('link', { name: 'Open as a page' });
            });

            it('stays whole while the page that shows it lies under the panel', async () => {
                vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
                const view = desk(notice);
                const thread = await reopen(view, onPage(view, { source }));
                thread.getByRole('button', { name: 'Save' });
            });

            it("replaces the parts of the user's screen that the page shows", async () => {
                const thread = await reopen(desk(notice), onPage(desk(words), { saved }), 't2');
                await click(thread.getByRole('button', { name: 'Replace Review desk' }));
                expect(written()).toEqual([['patch', saved.url, { source: { ...source, toolCallId: 't2' } }]]);
                expect(visits[0].options.preserveScroll).toBe(true);
            });
        });
    });
}
