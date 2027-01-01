import { rememberQuery } from '@halogenhq/core';
import { HttpResponseError, type HttpRequestConfig } from '@inertiajs/core';
import { screen, waitFor, within } from '@testing-library/dom';
import { describe, expect, it } from 'vitest';
import { announced, click, get, inVietnamese, press, said, settle, tabTo, type } from './harness';
import { member, panelPage } from './panel-page';
import type { Mount } from './scene';

const creatableResources = [
    { modelLabel: 'post', url: '/admin/posts/create' },
    { modelLabel: 'tag', url: '/admin/tags?create=1' },
];
const releases = {
    resource: 'posts',
    label: 'Posts',
    results: [
        {
            title: 'Zig 1.0',
            url: '/admin/posts/7',
            details: [
                { label: 'Author', value: 'Ann' },
                { label: 'Category', value: 'News' },
            ],
            actions: [{ name: 'view-on-blog', label: 'View on blog', url: 'https://theforge.example/zig' }],
        },
    ],
};
const meetups = {
    resource: 'meetups',
    label: 'Meetups',
    results: [{ title: 'Release party', url: '/admin/meetups/3/edit', details: [], actions: [] }],
};

export type PaletteOptions = {
    // Renders each case's scene.
    mount: Mount;
};

// Registers a Vitest test for each thing that the command palette finds and runs. The suite reads the visits that the
// panel asks Inertia's router for and the searches that it sends, and fails as `runCorpus` does.
export function runPalette({ mount }: PaletteOptions): void {
    describe('the command palette', { timeout: 20_000 }, () => {
        const scene = panelPage(mount);
        const { show, visits, requests, answers } = scene;

        const field = () => get('combobox', 'Search pages, actions and records');
        const open = async () => {
            await press(document.body, 'k', { code: 'KeyK', ctrlKey: true });
            return field();
        };
        const find = async (text: string) => type(await field(), text);
        const option = (name: string | RegExp) => get('option', name);
        const names = () => screen.queryAllByRole('option').map(said);
        // What a command visits, once the palette has closed.
        const choose = async (name: string | RegExp) => {
            const count = visits.length;
            await click(await option(name));
            await waitFor(() => expect(visits.length).toBeGreaterThan(count));
            const { path, query } = visits.at(-1)!;
            return query.size ? `${path}?${query}` : path;
        };

        it('is a combobox over its open list in a dialog, which Escape closes back to the focus', async () => {
            await show();
            const button = await get('button', 'Search');
            await tabTo(button);
            await click(button);
            const input = await field();
            await waitFor(() => expect(document.activeElement).toBe(input));
            expect(input.getAttribute('aria-expanded')).toBe('true');
            const list = document.getElementById(input.getAttribute('aria-controls')!)!;
            expect(list.getAttribute('role')).toBe('listbox');
            const active = () => said(document.getElementById(input.getAttribute('aria-activedescendant')!));
            expect(active()).toBe('Dashboard');
            await press(input, 'ArrowDown');
            expect(active()).toMatch(/^Articles/);
            await scene.audit();
            for (const hint of ['Move', 'Open', 'Close']) screen.getByText(hint);
            await press(input, 'Escape');
            await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
            await waitFor(() => expect(document.activeElement).toBe(button));
            await press(document.body, 'k', { code: 'KeyK', ctrlKey: true });
            expect(document.activeElement, 'it takes the letter typed next').toBe(screen.getByRole('combobox'));
        });

        it("offers the sidebar's pages with where they stand, then what the user may create", async () => {
            await show({ creatableResources });
            await open();
            await option('Dashboard');
            expect(names().slice(0, 6)).toEqual([
                'Dashboard',
                expect.stringMatching(/^Articles ?Newsroom$/),
                expect.stringMatching(/^Categories ?Articles$/),
                expect.stringMatching(/^Comments ?Newsroom$/),
                'Create post',
                'Create tag',
            ]);
            await show();
            await open();
            await option('Dashboard');
            expect(names().filter((name) => name?.startsWith('Create'))).toEqual([]);
        });

        it('matches the starts of the words, those of what a page stands under too', async () => {
            await show({ creatableResources });
            await open();
            await find('art');
            await waitFor(() =>
                expect(names()).toEqual([expect.stringMatching(/^Articles/), expect.stringMatching(/^Categories/)]),
            );
            // Its letters follow each other in “Create post”, and start none of its words.
            await find('eat');
            await waitFor(() => expect(names()).toEqual([]));
        });

        it('visits a page, a create page, or the list that creates in a modal over itself', async () => {
            const at = async (url: string, panel: object = {}) => {
                await show({ creatableResources, ...panel }, { url });
                await open();
            };
            await at('/admin/comments');
            expect(await choose(/^Categories/)).toBe('/admin/categories');
            await at('/admin/comments');
            expect(await choose('Create post')).toBe('/admin/posts/create');
            await at('/admin/comments');
            expect(await choose('Create tag')).toBe('/admin/tags?create=1');
            await at('/admin/tags?search=rust');
            expect(await choose('Create tag'), 'over the list as it is').toBe('/admin/tags?search=rust&create=1');
            expect(visits.at(-1)!.options.preserveState).toBe(true);
            // A panel that serves its host whole has an empty path.
            await at('/posts', { path: '' });
            expect(await choose('Dashboard')).toBe('/');
        });

        it('opens a list on the query that the user left it with', async () => {
            rememberQuery('list', { auth: { user: member } }, '/admin/posts', 'search=rust');
            await show({}, { user: member });
            await open();
            expect(await choose(/^Articles/)).toBe('/admin/posts?search=rust');
        });

        it('leaves a click with a modifier on what it leads to for the browser, which opens a tab', async () => {
            // Whether the panel left the click, which ends here, since jsdom opens no tab.
            const left = async (name: string | RegExp, modifier: MouseEventInit) => {
                let isLeft = false;
                const end = (event: Event) => {
                    isLeft = !event.defaultPrevented;
                    event.preventDefault();
                };
                window.addEventListener('click', end, { once: true });
                await click(await option(name), modifier);
                return isLeft;
            };
            const address = async (name: string | RegExp) => (await option(name)).getAttribute('href');
            answers(() => [releases]);
            rememberQuery('list', { auth: { user: member } }, '/admin/posts', 'search=rust');
            await show({ creatableResources, globalSearch: { debounce: 20, keyBindings: 'mod+k' } }, { user: member });
            await open();
            expect(await address(/^Articles/), 'the list as the user left it').toBe('/admin/posts?search=rust');
            expect(await address('Create post')).toBe('/admin/posts/create');
            await find('zig');
            expect(await address(/^Zig 1\.0/)).toBe('/admin/posts/7');
            expect(await address('View on blog: Zig 1.0')).toBe('https://theforge.example/zig');
            const { length } = visits;
            for (const modifier of [{ metaKey: true }, { ctrlKey: true }, { shiftKey: true }]) {
                expect(await left(/^Zig 1\.0/, modifier), JSON.stringify(modifier)).toBe(true);
            }
            await get('dialog');
            expect(visits, 'the page stays').toHaveLength(length);
            expect(await choose(/^Zig 1\.0/)).toBe('/admin/posts/7');
        });

        it("offers the records that the user opened last, and none of another user's", async () => {
            await show({}, { page: 'view', user: member });
            await get('heading', 'Rust in production');
            await show({}, { user: member });
            await open();
            expect(said(await option(/^Rust in production/))).toMatch(/post$/);
            await show({}, { user: { ...member, id: 2 } });
            await open();
            await option('Dashboard');
            expect(screen.queryByRole('option', { name: /^Rust in production/ })).toBeNull();
        });

        it("runs the page's actions, and names their keys", async () => {
            const publish = { name: 'publish', label: 'Publish', requiresConfirmation: false };
            await show(
                {},
                {
                    page: 'view',
                    headerActions: [{ ...publish, keyBindings: 'mod+shift+p' }],
                    props: { actionStates: { publish: {} } },
                },
            );
            await open();
            expect((await option(/^Keyboard shortcuts/)).getAttribute('aria-keyshortcuts')).toBe('?');
            expect((await option(/^Publish/)).getAttribute('aria-keyshortcuts')).toBe('Control+Shift+P');
            expect(await choose(/^Publish/)).toBe('/admin/posts/1/actions/publish');
        });

        it("lists each action of the page's header, which opens its dialog as its button does", async () => {
            const action = { requiresConfirmation: false };
            const note = { component: 'TextInput', name: 'note', label: 'Note' } as const;
            const headerActions = [
                { ...action, name: 'archive', label: 'Archive', modalHeading: 'Archive the post', schema: [note] },
                { ...action, name: 'sync', label: 'Sync' },
                { ...action, name: 'lock', label: 'Lock' },
                { ...action, name: 'hidden', label: 'Hide' },
            ];
            const actionStates = { archive: {}, sync: { label: 'Sync again' }, lock: { disabled: true } };
            await show({}, { page: 'view', headerActions, props: { actionStates } });
            await get('heading', 'Rust in production');
            await open();
            expect((await option('Lock')).getAttribute('aria-disabled')).toBe('true');
            await option('Sync again');
            expect(screen.queryByRole('option', { name: 'Hide' })).toBeNull();
            const { length } = visits;
            await click(await option('Archive'));
            within(await get('dialog', 'Archive the post')).getByRole('textbox', { name: 'Note' });
            expect(visits, 'nothing runs yet').toHaveLength(length);
        });

        it("finds the user's and the tenant's menus once the user types", async () => {
            const menus = {
                userMenu: { groups: [[{ label: 'Profile', url: '/admin/profile' }]] },
                tenant: {
                    name: 'The Forge',
                    url: '/admin/forge',
                    menu: { profile: { label: 'Masthead', url: '/admin/forge/masthead' } },
                },
            };
            const shown = { user: member, props: { tenants: [{ name: 'The Anvil', url: '/admin/anvil' }] } };
            const searched = async (text: string) => {
                await show(menus, shown);
                await open();
                await find(text);
            };
            await show(menus, shown);
            await open();
            await option('Dashboard');
            expect(names()).not.toContain('Log out');
            await searched('mast');
            await waitFor(() => expect(names()).toEqual(['Masthead']));
            await searched('dark');
            await waitFor(() => expect(names()).toEqual([expect.stringMatching(/^Dark ?Appearance$/)]));
            await searched('anvil');
            expect(await choose('The Anvil')).toBe('/admin/anvil');
            await searched('prof');
            expect(await choose('Profile')).toBe('/admin/profile');
            await searched('log out');
            expect(await choose('Log out')).toBe('/admin/logout');
            expect(visits.at(-1)!.method).toBe('post');
        });

        it('asks for the other tenants as the user types, on a page without them', async () => {
            const asked = () => visits.filter(({ options }) => options.only?.includes('tenants')).length;
            await show({ tenant: { name: 'The Forge', url: '/admin/forge', menu: {} } }, { user: member });
            await open();
            await settle();
            expect(asked()).toBe(0);
            await find('anvil');
            await waitFor(() => expect(asked()).toBe(1));
        });

        it("says how many commands the typing leaves, in the panel's language", async () => {
            await show(inVietnamese.panel);
            await press(document.body, 'k', { code: 'KeyK', ctrlKey: true });
            const input = await get('combobox');
            await type(input, 'comments');
            await waitFor(() => expect(announced()).toContain('1 kết quả'), { timeout: 3000 });
            await type(input, 'zzzz');
            await waitFor(() => expect(announced()).toContain('Không có kết quả'), { timeout: 3000 });
        });

        describe('searches the records, which', () => {
            const globalSearch = { debounce: 20, keyBindings: 'mod+k' };
            const searches = () => requests.filter(({ url }) => url === '/admin/global-search');

            it("follow the pages in the server's order, with their details and their actions", async () => {
                answers(() => [releases, meetups]);
                const pages = [{ label: 'Releases', url: '/admin/releases', activePattern: '/admin/releases*' }];
                await show({ globalSearch, navigation: [{ items: pages }] });
                await open();
                await find('release');
                // The server matched the post by its excerpt, so it stays whatever its title.
                expect(said(await option(/^Zig 1\.0/))).toMatch(/Author: Ann · Category: News$/);
                expect(searches().map(({ params }) => params)).toEqual([{ search: 'release' }]);
                await option('View on blog: Zig 1.0');
                within(await get('group', 'Meetups')).getByRole('option', { name: 'Release party' });
                const starts = ['Releases', 'Zig 1.0', 'Release party'];
                const places = starts.map((start) => names().findIndex((name) => name?.startsWith(start)));
                expect(places, 'in order').toEqual([...places].sort((a, b) => a - b));
                await waitFor(() => expect(announced()).toContain('2 results'));
                await scene.audit();
                const input = await field();
                const party = await option('Release party');
                for (let index = 0; index < names().length; index++) {
                    if (input.getAttribute('aria-activedescendant') === party.id) break;
                    await press(input, 'ArrowDown');
                }
                await press(input, 'Enter');
                await waitFor(() => expect(visits.map(({ path }) => path)).toEqual(['/admin/meetups/3/edit']));
            });

            it("lead to a group's other matches and to the user's saved views, which the count leaves out", async () => {
                const view = {
                    id: '1',
                    name: 'Release notes to check',
                    listLabel: 'Comments',
                    listUrl: '/admin/comments',
                    isOwn: true,
                    state: { query: 'tab=spam', layout: null },
                };
                const groups = [{ ...releases, allResultsUrl: '/admin/posts?search=release' }];
                answers(({ url }: HttpRequestConfig) => (url === '/admin/saved-views' ? [view] : groups));
                const search = async () => {
                    await show({ globalSearch, hasSavedViews: true }, { user: member });
                    requests.length = 0;
                    await open();
                    expect(requests).toEqual([]);
                    await find('release');
                };
                await search();
                await waitFor(() => expect(announced()).toContain('1 result'));
                expect(await choose('All results in Posts')).toBe('/admin/posts?search=release');
                await search();
                expect(await choose(/^Release notes to check/)).toBe('/admin/comments?tab=spam');
            });

            it('say that the server refused so many searches, or that one failed', async () => {
                const refused = (status: number) => () =>
                    Promise.reject(new HttpResponseError('refused', { status, data: '', headers: {} }));
                for (const [status, words] of [
                    [429, 'Too many searches. Wait a minute.'],
                    [500, "Couldn't search records. Try again."],
                ] as const) {
                    answers(refused(status));
                    await show({ globalSearch });
                    await open();
                    await find('release');
                    await waitFor(() => expect(announced()).toContain(words));
                }
            });

            it('are none of a panel without a global search', async () => {
                await show();
                await open();
                await find('release');
                await waitFor(() => expect(announced()).toContain('No results'));
                expect(searches()).toEqual([]);
            });
        });
    });
}
