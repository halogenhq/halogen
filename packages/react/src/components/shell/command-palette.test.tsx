// @vitest-environment jsdom
import { forgetUserStorage, rememberQuery } from '@halogenhq/core';
import { RECORD_MODAL_VISIT } from '@halogenhq/core/record-modal';
import { http, HttpResponseError } from '@inertiajs/core';
import { router, usePage } from '@inertiajs/react';
import { checkPattern, setPlatform, settle } from '@ui-sdk/core/testing';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import translations from '@halogenhq/core/lang/en.json';
import { CommandPalette } from '@/components/shell/command-palette';
import { useKeyBindings } from '@/hooks/use-key-bindings';
import { catalogOf, english } from '@/test/catalog';

beforeEach(() => setPlatform('other'));

afterEach(() => {
    cleanup();
    forgetUserStorage();
    vi.mocked(usePage).mockReset();
});

// `panel` adds to what the server gives the page, such as its sidebar.
function page(props: Record<string, unknown> = {}, user = 1, panel: Record<string, unknown> = {}, url = '/admin') {
    vi.mocked(usePage).mockReturnValue({
        url,
        props: {
            panel: {
                locale: 'en',
                catalogUrl: english,
                path: '/admin',
                navigation: [
                    { items: [{ label: 'Posts', url: '/admin/posts', activePattern: '/admin/posts*' }] },
                    {
                        label: 'Community',
                        items: [{ label: 'Comments', url: '/admin/comments', activePattern: '/admin/comments*' }],
                    },
                ],
                ...panel,
            },
            auth: { user: { id: user, name: 'Ada', email: null, avatarUrl: null } },
            ...props,
        },
    } as unknown as ReturnType<typeof usePage>);
}

function palette() {
    render(<CommandPalette open onOpenChange={() => {}} onShowShortcuts={() => {}} />);
}

describe('CommandPalette', () => {
    it("offers the sidebar's pages, which leave out the resources the user can't list", () => {
        page();
        palette();
        expect(screen.getByRole('option', { name: 'Dashboard' })).toBeTruthy();
        expect(screen.getByRole('option', { name: 'Posts' })).toBeTruthy();
        expect(screen.getByRole('option', { name: /^Comments/ })).toBeTruthy();
        expect(screen.queryByRole('option', { name: /Staff/ })).toBeNull();
        expect(screen.getByRole('option', { name: /Keyboard shortcuts/ })).toBeTruthy();
    });

    it('offers the pages nested under another, which their parent names, and finds them by it', () => {
        const categories = { label: 'Categories', url: '/admin/categories', activePattern: '/admin/categories*' };
        const posts = { label: 'Posts', url: '/admin/posts', activePattern: '/admin/posts*', children: [categories] };
        page({}, 1, { navigation: [{ items: [posts] }] });
        palette();
        expect(screen.getByRole('option', { name: /^Categories/ }).textContent).toBe('CategoriesPosts');
    });

    it('closes with a button on a phone', () => {
        page();
        palette();
        expect(screen.getByRole('button', { name: 'Close', hidden: true }).className).toContain('sm:hidden');
    });

    it('offers Create for each resource whose policy lets the user create, from any page', () => {
        const creatableResources = [
            { modelLabel: 'post', url: '/admin/posts/create' },
            { modelLabel: 'tag', url: '/admin/tags?create=1' },
        ];
        page({}, 1, { creatableResources });
        palette();
        expect(screen.getByRole('option', { name: 'Create post' })).toBeTruthy();
        expect(screen.getByRole('option', { name: 'Create tag' })).toBeTruthy();
        cleanup();

        page();
        palette();
        expect(screen.queryByRole('option', { name: /^Create/ })).toBeNull();
    });

    it('opens on the pages, then the actions, and matches the starts of their words', async () => {
        const creatableResources = [
            { modelLabel: 'post', url: '/admin/posts/create' },
            { modelLabel: 'comment', url: '/admin/comments/create' },
        ];
        page({}, 1, { creatableResources });
        palette();
        const options = () => screen.queryAllByRole('option').map((option) => option.textContent ?? '');
        expect(options().indexOf('Posts')).toBeLessThan(options().indexOf('Create post'));

        // "react" follows the letters of "Create comment" but starts none of its words.
        fireEvent.input(screen.getByRole('combobox'), { target: { value: 'react' } });
        await waitFor(() => expect(options()).toEqual([]));
        fireEvent.input(screen.getByRole('combobox'), { target: { value: 'po' } });
        await waitFor(() => expect(options()).toEqual(['Posts', 'Create post']));
    });

    it("visits a create page and a list, and opens a simple resource's modal over its own list", async () => {
        const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
        const creatableResources = [
            { modelLabel: 'post', url: '/admin/posts/create' },
            { modelLabel: 'tag', url: '/admin/tags?create=1' },
        ];
        function Palette() {
            const [open, setOpen] = useState(true);
            return <CommandPalette open={open} onOpenChange={setOpen} onShowShortcuts={() => {}} />;
        }
        const choose = async (name: string) => {
            render(<Palette />);
            await act(async () => {
                fireEvent.click(screen.getByRole('option', { name }));
                await settle();
            });
            cleanup();
        };

        page({}, 1, { creatableResources }, '/admin/tags?search=rust');
        await choose('Create tag');
        expect(visit).toHaveBeenLastCalledWith('/admin/tags?search=rust&create=1', RECORD_MODAL_VISIT);

        page({}, 1, { creatableResources }, '/admin/comments');
        await choose('Create tag');
        expect(visit).toHaveBeenLastCalledWith('/admin/tags?create=1');
        await choose('Create post');
        expect(visit).toHaveBeenLastCalledWith('/admin/posts/create');

        // A panel that serves its host whole has an empty path.
        page({}, 1, { path: '' }, '/posts');
        await choose('Dashboard');
        expect(visit).toHaveBeenLastCalledWith('/');
        page({}, 1, { creatableResources }, '/admin/comments');

        // A list opens on the query that the user left it with.
        rememberQuery('list', { auth: { user: { id: 1 } } }, '/admin/posts', 'search=rust');
        await choose('Posts');
        expect(visit).toHaveBeenLastCalledWith('/admin/posts?search=rust');
        visit.mockRestore();
    });

    it('lines up the secondary text of its rows in a column at their end, whatever their labels (B12)', () => {
        const records = [{ slug: 'posts', label: 'Post', key: '12', title: 'A very long title of a post', edit: true }];
        window.localStorage.setItem('halogen:recent-records', JSON.stringify({ owner: '1:/admin', records }));
        page();
        palette();
        for (const [option, detail] of [
            [/^A very long title/, 'Post'],
            [/^Comments/, 'Community'],
        ] as const) {
            const row = screen.getByRole('option', { name: option });
            const text = [...row.querySelectorAll('span')].find((span) => span.textContent === detail)!;
            expect(text.className).toContain('w-1/3');
            expect(text.className).toContain('shrink-0');
            expect(text.previousElementSibling!.className).toContain('min-w-0 flex-1 truncate');
        }
    });

    it("offers the records the user opened last, and none of another user's", () => {
        const records = [{ slug: 'posts', label: 'Post', key: '12', title: 'Rust 2027', edit: true }];
        window.localStorage.setItem('halogen:recent-records', JSON.stringify({ owner: '1:/admin', records }));

        page();
        palette();
        expect(screen.getByRole('option', { name: /^Rust 2027/ })).toBeTruthy();
        cleanup();

        page({}, 2);
        palette();
        expect(screen.queryByRole('option', { name: /Rust 2027/ })).toBeNull();
    });

    it("offers the page's actions with their keys, which run them from the palette too", () => {
        page();
        const publish = vi.fn();
        const onOpenChange = vi.fn();
        function Publish() {
            useKeyBindings([{ id: 'publish', label: 'Publish', keys: 'mod+shift+p', run: publish }]);
            return null;
        }
        const { rerender } = render(<Publish />);
        rerender(
            <>
                <Publish />
                <CommandPalette open onOpenChange={onOpenChange} onShowShortcuts={() => {}} />
            </>,
        );
        const option = screen.getByRole('option', { name: /^Publish/ });
        expect(option.getAttribute('aria-keyshortcuts')).toBe('Control+Shift+P');
        expect(screen.getByRole('option', { name: /^Keyboard shortcuts/ }).getAttribute('aria-keyshortcuts')).toBe('?');

        fireEvent.keyDown(screen.getByRole('combobox'), { key: 'P', code: 'KeyP', ctrlKey: true, shiftKey: true });
        expect(onOpenChange).toHaveBeenCalledWith(false);
    });

    it("finds the user's and the tenant's menus once the user types", async () => {
        const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
        const menus = {
            userMenu: { groups: [[{ label: 'Profile', url: '/admin/profile' }]] },
            tenant: {
                name: 'The Forge',
                url: '/admin/forge',
                menu: { profile: { label: 'Masthead', url: '/admin/forge/masthead' } },
            },
        };
        page({}, 1, menus);
        const { rerender } = render(<CommandPalette open onOpenChange={() => {}} onShowShortcuts={() => {}} />);
        const names = () => screen.queryAllByRole('option').map((option) => option.textContent);
        const type = (value: string) => fireEvent.input(screen.getByRole('combobox'), { target: { value } });
        expect(names()).not.toContain('Log out');
        type('mast');
        await waitFor(() => expect(names()).toEqual(['Masthead']));
        await waitFor(() => expect(reload).toHaveBeenCalledWith(expect.objectContaining({ only: ['tenants'] })));
        page({ tenants: [{ name: 'The Anvil', url: '/admin/anvil' }] }, 1, menus);
        rerender(<CommandPalette open onOpenChange={() => {}} onShowShortcuts={() => {}} />);
        type('anvil');
        await waitFor(() => expect(names()).toEqual(['The Anvil']));
        type('dark');
        await waitFor(() => expect(names()).toEqual(['DarkAppearance']));
        cleanup();

        function Palette() {
            const [open, setOpen] = useState(true);
            return <CommandPalette open={open} onOpenChange={setOpen} onShowShortcuts={() => {}} />;
        }
        for (const [query, name] of [
            ['prof', 'Profile'],
            ['log out', 'Log out'],
        ]) {
            render(<Palette />);
            type(query);
            const option = await screen.findByRole('option', { name });
            await act(async () => {
                fireEvent.click(option);
                await settle();
            });
            cleanup();
        }
        expect(visit).toHaveBeenCalledWith('/admin/profile');
        expect(post).toHaveBeenCalledWith('/admin/logout', {}, expect.anything());
        vi.restoreAllMocks();
    });

    describe('global search', () => {
        const groups = [
            {
                resource: 'posts',
                label: 'posts',
                results: [
                    {
                        title: 'Zig release notes',
                        url: '/admin/posts/7',
                        details: [
                            { label: 'Author', value: 'Ann' },
                            { label: 'Category', value: 'News' },
                        ],
                        actions: [
                            {
                                name: 'view-on-blog',
                                label: 'View on blog',
                                url: 'https://theforge.example/zig',
                                openUrlInNewTab: true,
                            },
                        ],
                    },
                ],
            },
            {
                resource: 'meetups',
                label: 'meetups',
                results: [{ title: 'Release party', url: '/admin/meetups/3/edit', details: [], actions: [] }],
            },
        ];
        const searchable = { globalSearch: { debounce: 300, keyBindings: 'mod+k' } };

        // The global search's endpoint answers each search with `answer`.
        function searching(
            answer: (request: { url: string }) => Promise<unknown>,
            panel: Record<string, unknown> = {},
        ) {
            vi.mocked(usePage).mockReturnValue({
                props: {
                    panel: {
                        locale: 'en',
                        catalogUrl: english,
                        path: '/admin',
                        navigation: [{ items: [{ label: 'Releases', url: '/admin/releases', activePattern: '' }] }],
                        ...searchable,
                        ...panel,
                    },
                    auth: { user: { id: 1, name: 'Ada', email: null, avatarUrl: null } },
                },
            } as unknown as ReturnType<typeof usePage>);
            const request = vi.fn(answer);
            vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
            return request;
        }

        async function type(text: string) {
            fireEvent.input(screen.getByRole('combobox'), { target: { value: text } });
            await vi.advanceTimersByTimeAsync(300);
        }

        // The debounce's timeouts alone: UI SDK schedules its own work on the frames that the other fakes would hold.
        beforeEach(() => vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] }));

        // jsdom's rendering scheduler keeps one timer for every animation frame of the window, which would stay fake and
        // stop the frames of the tests after this group, so it runs before the real timers come back.
        afterEach(() => {
            cleanup();
            vi.runOnlyPendingTimers();
            vi.restoreAllMocks();
            vi.useRealTimers();
        });

        it("shows each resource's records in the server's order after the pages, with details and actions", async () => {
            const request = searching(async () => ({ data: JSON.stringify(groups) }));
            palette();
            await type('release');
            expect(request).toHaveBeenCalledWith(
                expect.objectContaining({ url: '/admin/global-search', params: { search: 'release' } }),
            );
            const options = screen.getAllByRole('option').map((option) => option.textContent);
            const page = options.findIndex((text) => text?.startsWith('Releases'));
            const post = options.findIndex((text) => text?.startsWith('Zig release notes'));
            const meetup = options.findIndex((text) => text?.startsWith('Release party'));
            expect(page).toBeLessThan(post);
            expect(post).toBeLessThan(meetup);
            // The server matched the post by its excerpt: the palette keeps it whatever its title.
            expect(screen.getByRole('option', { name: /^Zig release notes/ }).textContent).toContain(
                'Author: Ann · Category: News',
            );
            expect(screen.getByRole('option', { name: 'View on blog: Zig release notes' })).toBeTruthy();
            expect(screen.getByRole('group', { name: 'meetups' })).toBeTruthy();
            expect(document.querySelector('[data-slot="command-status"]')?.textContent).toBe('2 results');
        });

        it("links a group's other matches and the user's saved views to their lists", async () => {
            const allResultsUrl = '/admin/posts?search=release';
            const spam = {
                id: '1',
                name: 'Release notes to check',
                listLabel: 'Comments',
                listUrl: '/admin/comments',
                isOwn: true,
                state: { query: 'tab=spam', layout: null },
            };
            const answers: Record<string, unknown> = {
                '/admin/global-search': [{ ...groups[0], allResultsUrl }, groups[1]],
                '/admin/saved-views': [spam],
            };
            const request = searching(async ({ url }) => ({ data: JSON.stringify(answers[url]) }), {
                hasSavedViews: true,
            });
            const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
            function Palette() {
                const [open, setOpen] = useState(true);
                return <CommandPalette open={open} onOpenChange={setOpen} onShowShortcuts={() => {}} />;
            }
            const choose = async (name: RegExp) => {
                render(<Palette />);
                expect(request).not.toHaveBeenCalled();
                await type('release');
                // The records are what it counts, whatever leads to their list.
                expect(document.querySelector('[data-slot="command-status"]')?.textContent).toBe('2 results');
                await act(async () => {
                    fireEvent.click(screen.getByRole('option', { name }));
                    await vi.advanceTimersByTimeAsync(300);
                });
                cleanup();
                request.mockClear();
            };
            await choose(/^All results in posts$/);
            expect(visit).toHaveBeenLastCalledWith(allResultsUrl);
            await choose(/^Release notes to check/);
            expect(visit).toHaveBeenLastCalledWith('/admin/comments?tab=spam');
        });

        it('opens a record on Enter, once the palette has closed', async () => {
            searching(async () => ({ data: JSON.stringify(groups) }));
            const onOpenChange = vi.fn();
            render(<CommandPalette open onOpenChange={onOpenChange} onShowShortcuts={() => {}} />);
            await type('zig');
            const input = screen.getByRole('combobox');
            const post = screen.getByRole('option', { name: /^Zig release notes/ });
            while (input.getAttribute('aria-activedescendant') !== post.id) {
                fireEvent.keyDown(input, { key: 'ArrowDown' });
            }
            fireEvent.keyDown(input, { key: 'Enter' });
            expect(onOpenChange).toHaveBeenCalledWith(false);
        });

        it('says how many commands match without a record, that it was throttled, or that it failed', async () => {
            searching(async () => ({ data: '[]' }));
            palette();
            await type('releases');
            expect(document.querySelector('[data-slot="command-status"]')?.textContent).toBe('1 result');
            expect(document.querySelector('[data-slot="command-status"]')?.className).toContain('sr-only');
            cleanup();

            const response = { status: 429, data: '', headers: {} };
            searching(async () => Promise.reject(new HttpResponseError('Too Many Requests', response as never)));
            palette();
            await type('release');
            expect(document.querySelector('[data-slot="command-status"]')?.textContent).toBe(
                translations['global_search.throttled'],
            );
            cleanup();

            searching(async () => Promise.reject(new Error('offline')));
            palette();
            await type('release');
            expect(document.querySelector('[data-slot="command-status"]')?.textContent).toBe(
                translations['global_search.failed'],
            );
        });

        it('searches nothing in a panel without a global search', async () => {
            const request = searching(async () => ({ data: JSON.stringify(groups) }));
            page();
            palette();
            await type('release');
            expect(request).not.toHaveBeenCalled();
            expect(screen.queryByRole('option', { name: /Zig/ })).toBeNull();
        });
    });

    it('searches in a field named by its placeholder, over hints for its keys', () => {
        page();
        palette();
        const input = screen.getByRole('combobox', { name: 'Search pages, actions and records' });
        expect(input.dataset.slot).toBe('command-input');
        const hints = screen.getByText('Move').closest('[aria-hidden="true"]') as HTMLElement;
        // UI SDK wraps a key's name in a left-to-right isolate.
        expect(hints.textContent).toBe('MoveOpenEscClose');
        expect(hints.querySelectorAll('[data-slot="kbd"]')).toHaveLength(4);
        expect(hints.className).toContain('max-md:hidden');
        expect(hints.className).toContain('pointer-coarse:hidden');
    });

    // UI SDK's Command is a combobox whose listbox is always shown, and Escape closes the palette rather than the list,
    // which `checkPattern`'s combobox doesn't describe: the combobox's own parts are checked by hand.
    it('hints Escape by the word on its key, as Apple writes it on the key too', () => {
        setPlatform('apple');
        page();
        palette();
        const hints = screen.getByText('Move').closest('[aria-hidden="true"]');
        expect(hints?.textContent).toContain('EscClose');
        expect(hints?.textContent).not.toContain('⎋');
    });

    it('is a combobox over an always-shown listbox in a modal dialog, which Escape closes back to the focus', async () => {
        page();
        function Palette() {
            const [open, setOpen] = useState(false);
            return (
                <>
                    <button onClick={() => setOpen(true)}>Search</button>
                    <CommandPalette open={open} onOpenChange={setOpen} onShowShortcuts={() => {}} />
                </>
            );
        }
        render(<Palette />);
        const search = screen.getByRole('button', { name: 'Search' });
        const open = async () => {
            act(() => search.focus());
            await act(async () => {
                fireEvent.click(search);
                await settle();
            });
        };

        await open();
        const input = screen.getByRole('combobox');
        expect(document.activeElement).toBe(input);
        expect(input.getAttribute('aria-expanded')).toBe('true');
        const list = document.getElementById(input.getAttribute('aria-controls')!);
        expect(list?.getAttribute('role')).toBe('listbox');
        expect(input.getAttribute('aria-activedescendant')).toBe(screen.getByRole('option', { name: 'Dashboard' }).id);
        fireEvent.keyDown(input, { key: 'ArrowDown' });
        expect(input.getAttribute('aria-activedescendant')).toBe(screen.getByRole('option', { name: 'Posts' }).id);

        await act(async () => {
            await checkPattern(document.body, 'dialog');
        });
        expect(screen.queryByRole('dialog')).toBeNull();
        expect(document.activeElement).toBe(search);
    });

    // T35.9: the commands that a search leaves are announced in the panel's language, not UI SDK's English.
    it("says how many commands the typing leaves in the panel's language", async () => {
        const catalogUrl = catalogOf({
            'controls.results.one': ':count kết quả',
            'controls.results.other': ':count kết quả',
            'command_palette.empty': 'Không có kết quả',
        });
        page({}, 1, { locale: 'vi', catalogUrl });
        palette();
        const announced = () => screen.queryAllByRole('status').map((region) => region.textContent ?? '');
        fireEvent.input(screen.getByRole('combobox'), { target: { value: 'Posts' } });
        await waitFor(() => expect(announced()).toContain('1 kết quả'), { timeout: 3000 });
        fireEvent.input(screen.getByRole('combobox'), { target: { value: 'zzzz' } });
        await waitFor(() => expect(announced()).toContain('Không có kết quả'), { timeout: 3000 });
    });
});
