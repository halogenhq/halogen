import type { Notification, PanelTenant, TenantItem } from '@halogenhq/core';
import { HttpNetworkError } from '@inertiajs/core';
import { screen, waitFor, within } from '@testing-library/dom';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import {
    announced,
    click,
    described,
    find,
    get,
    press,
    recordVisits,
    said,
    server,
    settle,
    stage,
    type,
} from './harness';
import { member, newsroom, panelPage } from './panel-page';
import type { Mount } from './scene';
import { scenePage } from './scene-page';

const anvil: TenantItem = { name: 'The Anvil', url: 'https://example.com/admin/anvil/posts' };
const forge: PanelTenant = {
    name: 'The Forge',
    label: 'Current publication',
    url: 'https://example.com/admin/forge',
    menu: {
        items: [{ label: 'Style guide', url: 'https://example.com/admin/forge/style-guide' }],
        profile: { label: 'Publication profile', url: 'https://example.com/admin/forge/profile' },
        billing: { label: 'Billing', url: 'https://example.com/admin/forge/billing' },
        registration: { label: 'Register publication', url: 'https://example.com/admin/new' },
    },
};

const follows = (first: HTMLElement, next: HTMLElement) =>
    (first.compareDocumentPosition(next) & Node.DOCUMENT_POSITION_FOLLOWING) !== 0;

export type ShellOptions = {
    // Renders each case's scene.
    mount: Mount;
};

// Registers a Vitest test for each part of the panel around a page: its navigation, its top bar, the user's and the
// tenant's menus, a phone's sheet and the notifications. The suite reads the visits that the panel asks Inertia's router
// for, and fails as `runCorpus` does, on a console error or an axe violation.
export function runShell({ mount }: ShellOptions): void {
    describe('the panel', { timeout: 20_000 }, () => {
        const scene = panelPage(mount);
        const { show, visits } = scene;
        const onPhone = () => vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
        const navigation = async () => within(await get('navigation', 'Navigation'));
        const banner = async () => within(await get('banner'));
        const toggle = async () => (await banner()).getByRole('button', { name: 'Toggle sidebar' });
        const current = async () =>
            (await navigation())
                .queryAllByRole('link')
                .filter((link) => link.getAttribute('aria-current') === 'page')
                .map(said);
        const send = async (name: string, to: string) => {
            const visit = {
                id: 'visit-1',
                url: new URL(to, location.href),
                method: 'get',
                only: [],
                except: [],
                reset: [],
            };
            document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit }, cancelable: true }));
            await settle();
        };

        describe('has a sidebar, which', () => {
            it('nests a child under its parent, and marks the item of the page', async () => {
                await show({}, { url: '/admin/categories/1/edit' });
                const nav = await navigation();
                const parent = nav.getByRole('link', { name: 'Articles' });
                expect(parent.closest('li')!.contains(nav.getByRole('link', { name: 'Categories' }))).toBe(true);
                expect(await current()).toEqual(['Categories']);
                const sidebar = await get('complementary', 'Sidebar');
                expect((await toggle()).getAttribute('aria-controls')).toBe(sidebar.id);
                await scene.audit();
                await show({}, { url: '/admin?range=30d' });
                expect(await current()).toEqual(['Dashboard']);
            });

            it('starts with the home, which its dashboard names', async () => {
                const first = async () => said((await navigation()).getAllByRole('link')[0]);
                await show();
                expect(await first()).toBe('Dashboard');
                await show({ homeLabel: 'Newsroom' });
                expect(await first()).toBe('Newsroom');
                await press(document.body, 'k', { code: 'KeyK', ctrlKey: true });
                await get('option', 'Newsroom');
                expect(screen.queryByRole('option', { name: 'Dashboard' })).toBeNull();
            });

            it('marks the item of a visit from the click until it lands or fails', async () => {
                await show({}, { url: '/admin/posts' });
                expect(await current()).toEqual(['Articles']);
                await send('before', '/admin/categories');
                await waitFor(async () => expect(await current()).toEqual(['Categories']));
                await send('finish', '/admin/categories');
                await waitFor(async () => expect(await current()).toEqual(['Articles']));
            });

            it('opens a collapsed group that holds the page, until the user closes it', async () => {
                const groups = [{ ...newsroom, collapsible: true, collapsed: true }];
                await show({ navigation: groups }, { url: '/admin/comments' });
                const group = (await navigation()).getByRole('button', { name: 'Newsroom' });
                expect([group.getAttribute('aria-expanded'), await current()]).toEqual(['true', ['Comments']]);
                await click(group);
                expect(group.getAttribute('aria-expanded')).toBe('false');
                await show({ navigation: groups }, { url: '/admin/tags' });
                expect((await get('button', 'Newsroom')).getAttribute('aria-expanded')).toBe('false');
            });

            it('describes an item by its count, with what it counts', async () => {
                const navigationBadges = {
                    '/admin/posts': { label: '12' },
                    '/admin/comments': { label: '4', color: 'warning', tooltip: 'Comments awaiting review' },
                };
                await show({}, { props: { navigationBadges } });
                const nav = await navigation();
                nav.getByRole('link', { name: 'Articles', description: '12' });
                nav.getByRole('link', { name: 'Comments', description: /^4 ?Comments awaiting review$/ });
                await scene.audit();
            });

            it('visits a page of the panel in place, and leaves for another site', async () => {
                const items = [
                    { label: 'Activity', url: `${location.origin}/admin/activity`, activePattern: '' },
                    { label: 'Analytics', url: 'https://analytics.example.com/forge', activePattern: '' },
                ];
                await show({ navigation: [{ items }] });
                const nav = await navigation();
                await click(nav.getByRole('link', { name: 'Activity' }));
                expect(visits.map(({ path }) => path)).toEqual(['/admin/activity']);
                const analytics = nav.getByRole('link', { name: 'Analytics' });
                // jsdom loads no other document, which the browser does for a plain link.
                analytics.addEventListener('click', (event) => event.preventDefault());
                await click(analytics);
                expect(visits).toHaveLength(1);
            });

            it('opens over the page below its breakpoint, from its toggle and its shortcut', async () => {
                const width = vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(900);
                await show();
                expect(screen.queryByRole('complementary', { name: 'Sidebar' })).toBeNull();
                const button = await toggle();
                expect([button.getAttribute('aria-expanded'), button.getAttribute('aria-controls')]).toEqual([
                    'false',
                    null,
                ]);
                await click(button);
                within(await get('dialog', 'Sidebar')).getByRole('navigation', { name: 'Navigation' });
                expect(button.getAttribute('aria-expanded')).toBe('true');
                await press(document.body, 'b', { code: 'KeyB', ctrlKey: true });
                await waitFor(() => expect(button.getAttribute('aria-expanded')).toBe('false'));
                expect(document.cookie, 'the docked sidebar keeps its state').not.toContain('sidebar_state');
                await show({ sidebar: { breakpoint: 'md' } });
                await get('complementary', 'Sidebar');
                width.mockRestore();
            });

            it('leaves the shortcut to an editor that takes the key', async () => {
                await show();
                const button = await toggle();
                const main = await get('main');
                main.addEventListener('keydown', (event) => event.preventDefault(), { once: true });
                await press(main, 'b', { code: 'KeyB', ctrlKey: true });
                expect(button.getAttribute('aria-expanded')).toBe('true');
                await press(main, 'b', { code: 'KeyB', ctrlKey: true });
                expect(button.getAttribute('aria-expanded')).toBe('false');
            });

            it("closes a phone's sheet as a visit starts, or from its Close, even where it never collapses", async () => {
                onPhone();
                await show({ sidebar: { collapsible: 'none' } });
                expect(screen.queryByRole('navigation', { name: 'Navigation' })).toBeNull();
                const button = await toggle();
                const isOpen = () => button.getAttribute('aria-expanded') === 'true';
                await click(button);
                const sheet = within(await get('dialog', 'Sidebar'));
                await click(sheet.getByRole('button', { name: 'Close' }));
                await waitFor(() => expect(isOpen()).toBe(false));
                await click(button);
                await waitFor(() => expect(isOpen()).toBe(true));
                await send('before', '/admin/comments');
                await waitFor(() => expect(isOpen()).toBe(false));
            });

            it('makes room for the assistant beside a narrow page, and comes back as the user left it', async () => {
                const assistant = { conversationsUrl: '/admin/assistant/conversations' };
                await show({ assistant }, { user: member });
                const isOpen = async () => (await toggle()).getAttribute('aria-expanded');
                const open = async () => click(await get('button', 'Open the assistant'));
                const close = async () => click(await get('button', 'Close'));
                await open();
                expect(await isOpen()).toBe('false');
                await close();
                expect(await isOpen()).toBe('true');
                await open();
                await click(await toggle());
                expect(await isOpen(), 'the user opens it all the same').toBe('true');
                await click(await toggle());
                await close();
                expect(await isOpen(), 'and what they chose stays').toBe('false');
            });
        });

        describe('has a top bar, which', () => {
            const crumbs = () => get('navigation', 'Breadcrumb');

            it("holds the sidebar's toggle, the breadcrumbs, the search and the user's menu, in that order", async () => {
                await show({ userMenu: {} }, { page: 'view', user: member });
                const bar = await banner();
                const order = [
                    await toggle(),
                    bar.getByRole('navigation', { name: 'Breadcrumb' }),
                    bar.getByRole('button', { name: 'Search' }),
                    bar.getByRole('button', { name: /Linh Tran/ }),
                ];
                for (const [index, next] of order.slice(1).entries()) expect(follows(order[index], next)).toBe(true);
                expect(screen.getAllByRole('button', { name: /Linh Tran/ })).toHaveLength(1);
                await scene.audit();
            });

            it('takes the navigation, with each group as a disclosure of its items', async () => {
                await show({ topNavigation: true }, { page: 'view', url: '/admin/categories/1' });
                await click(await get('button', 'Newsroom'));
                const categories = (await navigation()).getByRole('link', { name: 'Categories' });
                expect(categories.getAttribute('aria-current')).toBe('page');
                expect((await get('banner')).contains(await crumbs())).toBe(false);
            });

            it("leaves the breadcrumbs over the page's heading in a panel without it", async () => {
                await show({ withoutTopbar: true }, { page: 'view' });
                expect(screen.queryByRole('banner')).toBeNull();
                expect(follows(await crumbs(), screen.getByRole('heading', { level: 1 }))).toBe(true);
                screen.getByRole('button', { name: 'Toggle sidebar', expanded: true });
                await show({ withoutTopbar: true, withoutNavigation: true }, { page: 'view' });
                await crumbs();
                expect(screen.queryByRole('button', { name: 'Toggle sidebar' })).toBeNull();
                await show({ withoutNavigation: true }, { page: 'view' });
                expect(screen.queryByRole('navigation', { name: 'Navigation' })).toBeNull();
                expect(said(await get('banner'))).toContain('The Forge');
            });

            it('names the environment', async () => {
                const environment = { label: 'Staging', color: 'warning' };
                await show({ environment });
                const [name] = await find({ text: 'Environment: Staging' });
                expect(follows(name, (await banner()).getByRole('button', { name: 'Search' }))).toBe(true);
                await show({ environment, withoutTopbar: true });
                await find({ text: 'Environment: Staging' });
                await show();
                expect(screen.queryByText(/^Environment/)).toBeNull();
            });

            it('links a phone back up one level', async () => {
                onPhone();
                await show({}, { page: 'view' });
                const back = (await banner()).getByRole<HTMLAnchorElement>('link', { name: 'Back to Posts' });
                expect(back.pathname).toBe('/admin/posts');
            });
        });

        describe("has the user's menu, which", () => {
            const open = async (panel: object, menu: object = {}) => {
                await show({ userMenu: menu, ...panel }, { user: member });
                await click(await get('button', /Linh Tran/));
            };

            it("lists the panel's languages, each in its own, and switches without leaving the page", async () => {
                await open({ locales: ['vi', 'en'] });
                const vietnamese = await get('menuitemradio', 'Tiếng Việt');
                expect([vietnamese.getAttribute('aria-checked'), vietnamese.getAttribute('lang')]).toEqual([
                    'false',
                    'vi',
                ]);
                expect((await get('menuitemradio', 'English')).getAttribute('aria-checked')).toBe('true');
                await scene.audit();
                await click(vietnamese);
                const [visit] = visits;
                expect([visit.method, visit.path, visit.data]).toEqual(['put', '/admin/locale', { locale: 'vi' }]);
                expect(visit.options.preserveState, 'a form keeps its input').not.toBe(false);
                await open({});
                await get('menuitem', /Log out/);
                expect(screen.queryByRole('menuitemradio', { name: 'English' })).toBeNull();
            });

            it("sits at the sidebar's foot where the panel places it there", async () => {
                await show({ userMenu: { position: 'sidebar' } }, { user: member });
                const button = await get('button', /Linh Tran/);
                expect((await get('banner')).contains(button)).toBe(false);
            });

            it("gives a guest the panel's login page in its place, or nothing without one", async () => {
                const loginUrl = '/admin/login';
                await show({ loginUrl });
                const link = (await banner()).getByRole<HTMLAnchorElement>('link', { name: 'Log in' });
                expect(link.pathname).toBe(loginUrl);
                await show({ loginUrl, withoutTopbar: true });
                within(await get('complementary', 'Sidebar')).getByRole('link', { name: 'Log in' });
                await show();
                expect(screen.queryByRole('link', { name: 'Log in' })).toBeNull();
            });
        });

        describe("has the tenant's menu, which", () => {
            const open = async (tenant: PanelTenant, tenants?: TenantItem[]) => {
                await show({ tenant }, { user: member, props: { tenants } });
                await click(await get('button', /The Forge/));
                return within(await get('dialog', 'Switch tenant'));
            };

            it('sits over the navigation, or in the top bar of a panel without one', async () => {
                await show({ tenant: { ...forge, name: 'The Hammer' } }, { user: member });
                const sidebar = within(await get('complementary', 'Sidebar'));
                const button = await sidebar.findByRole('button', { name: /The Hammer/ });
                expect(follows(button, sidebar.getByRole('navigation', { name: 'Navigation' }))).toBe(true);
                expect((await banner()).queryByRole('button', { name: /The Hammer/ })).toBeNull();
                await show({ tenant: { ...forge, name: 'The Hammer' }, withoutNavigation: true }, { user: member });
                await (await banner()).findByRole('button', { name: /The Hammer/ });
            });

            it('asks for the other tenants as it opens, unless the page has them or it switches none', async () => {
                const asked = () => visits.filter(({ options }) => options.only?.includes('tenants')).length;
                await show({ tenant: forge }, { user: member });
                await get('button', /The Forge/);
                expect(asked()).toBe(0);
                const menu = await open(forge);
                menu.getByLabelText('Loading');
                await waitFor(() => expect(asked()).toBe(1));
                await open(forge, [anvil]);
                const plain = await open({ ...forge, menu: { ...forge.menu, withoutSwitcher: true } });
                plain.getByRole('link', { name: 'Billing' });
                expect(plain.queryByRole('list', { name: 'Switch to' })).toBeNull();
                await settle();
                expect(asked()).toBe(1);
            });

            it("lists the other tenants, then the host's items, the profile, the billing and the registration", async () => {
                const menu = await open(forge, [anvil]);
                expect(menu.getAllByRole('link').map((link) => [said(link), link.getAttribute('href')])).toEqual([
                    [expect.stringMatching(/The Anvil$/), 'https://example.com/admin/anvil/posts'],
                    ['Style guide', 'https://example.com/admin/forge/style-guide'],
                    ['Publication profile', 'https://example.com/admin/forge/profile'],
                    ['Billing', 'https://example.com/admin/forge/billing'],
                    ['Register publication', 'https://example.com/admin/new'],
                ]);
                await scene.audit();
            });

            it("visits a tenant on the page's origin, and loads another host in full", async () => {
                const here = { name: 'The Anvil', url: `${location.origin}/admin/anvil/posts` };
                const elsewhere = { name: 'The Hammer', url: 'https://hammer.example.com/admin/posts' };
                const stay = (event: Event) => event.preventDefault();
                document.addEventListener('click', stay);
                const paths = () => visits.filter(({ options }) => !options.only?.length).map(({ path }) => path);
                try {
                    await click((await open(forge, [here, elsewhere])).getByRole('link', { name: /The Hammer/ }));
                    expect(paths()).toEqual([]);
                    await click((await open(forge, [here, elsewhere])).getByRole('link', { name: /The Anvil/ }));
                    expect(paths()).toEqual(['/admin/anvil/posts']);
                } finally {
                    document.removeEventListener('click', stay);
                }
            });

            it('searches the tenants from ten on, whatever the case and the accents', async () => {
                const tenants = Array.from({ length: 9 }, (_, index) => ({
                    name: `Title ${index}`,
                    url: `https://example.com/admin/title-${index}`,
                }));
                expect((await open(forge, tenants)).queryByRole('searchbox')).toBeNull();
                const menu = await open(forge, [...tenants, { name: 'Tạp chí Rèn', url: 'https://example.com/ren' }]);
                await type(menu.getByRole('searchbox', { name: 'Search tenants' }), 'tap chi');
                expect(within(menu.getByRole('list', { name: 'Switch to' })).getAllByRole('link')).toHaveLength(1);
                await type(menu.getByRole('searchbox'), 'nothing');
                expect(said(menu.getByRole('status'))).toBe('No tenant matches');
            });
        });

        describe('follows the network, and', () => {
            // The notifications speak the language of the visit that showed the page.
            beforeEach(() => {
                const page = scenePage({ toasts: [] });
                document.dispatchEvent(new CustomEvent('inertia:navigate', { detail: { page } }));
            });
            const listUrl = new URL('/admin/posts?page=2', location.href);
            // Whether the panel said what became of a visit that the network failed, in place of Inertia's own dialog.
            const fail = async (visit: object, meanwhile = () => {}) => {
                const detail = {
                    visit: { url: listUrl, only: [], except: [], prefetch: false, async: false, ...visit },
                };
                document.dispatchEvent(new CustomEvent('inertia:start', { detail }));
                meanwhile();
                const error = new CustomEvent('inertia:networkError', {
                    cancelable: true,
                    detail: { error: new HttpNetworkError('Network error', listUrl.href) },
                });
                document.dispatchEvent(error);
                document.dispatchEvent(new CustomEvent('inertia:finish', { detail }));
                await settle();
                return error.defaultPrevented;
            };
            const UNSAVED = "The server couldn't be reached, so nothing was saved";
            const UNLOADED = "The page couldn't load. Check your connection and try again.";

            it('says that the browser is offline for as long as it is', async () => {
                const goes = async (event: 'online' | 'offline') => {
                    vi.spyOn(navigator, 'onLine', 'get').mockReturnValue(event === 'online');
                    window.dispatchEvent(new Event(event));
                    await settle();
                };
                const offline = "You're offline. Nothing can be saved until the connection is back.";
                await show();
                expect(announced()).not.toContain(offline);
                await goes('offline');
                await waitFor(() => expect(announced()).toContain(offline));
                await scene.audit();
                await goes('online');
                await waitFor(() => expect(announced()).not.toContain(offline));
            });

            it('offers to load a page again that it failed', async () => {
                await show();
                expect(await fail({ method: 'get' })).toBe(true);
                await find({ text: UNLOADED });
                await click(await get('button', 'Try again'));
                await waitFor(() =>
                    expect(visits.map(({ path, query }) => `${path}?${query}`)).toEqual(['/admin/posts?page=2']),
                );
            });

            it('says that a write was not saved, an optimistic one and one beside a reload too', async () => {
                const reload = { url: listUrl, method: 'get', async: true, prefetch: false };
                const beside = () =>
                    void document.dispatchEvent(new CustomEvent('inertia:start', { detail: { visit: reload } }));
                for (const [visit, meanwhile] of [
                    [{ method: 'post' }],
                    [{ method: 'patch', async: true }],
                    [{ method: 'patch' }, beside],
                ] as const) {
                    await show();
                    expect(await fail(visit, meanwhile)).toBe(true);
                    await find({ text: UNSAVED });
                    expect(screen.queryByRole('button', { name: 'Try again' }), 'it may not be safe twice').toBeNull();
                }
            });

            it('says nothing of a reload in the background, and leaves a prefetch alone', async () => {
                await show();
                expect(await fail({ method: 'get', async: true })).toBe(true);
                expect(await fail({ method: 'get', prefetch: true })).toBe(false);
                expect(screen.queryByText(UNLOADED)).toBeNull();
            });
        });

        describe('has a sheet of its shortcuts, which', () => {
            it('opens on "?", lists what can run, turns single keys off, and closes on Escape', async () => {
                await show();
                await press(document.body, '?', { code: 'Slash', shiftKey: true });
                const sheet = await get('dialog', 'Keyboard shortcuts');
                await waitFor(() => expect(document.activeElement).toBe(sheet));
                within(sheet).getByRole('region', { name: 'Everywhere' });
                within(sheet).getByRole('region', { name: 'Rows of the table' });
                const single = within(sheet).getByRole('switch', { name: 'Single-key shortcuts' });
                expect(single.getAttribute('aria-checked')).toBe('true');
                await scene.audit();
                await click(single);
                expect(single.getAttribute('aria-checked')).toBe('false');
                await press(sheet, 'Escape');
                await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
                await press(document.body, '?', { code: 'Slash', shiftKey: true });
                expect(screen.queryByRole('dialog')).toBeNull();
            });
        });
    });

    describe('a notification', { timeout: 20_000 }, () => {
        const scene = stage(mount);
        const visits = recordVisits();
        const { requests, answers } = server();
        const toast = async (title: string) => {
            const [text] = await find({ text: title });
            return waitFor(() => {
                const owner = text.closest<HTMLElement>('[aria-labelledby]');
                expect(owner).not.toBeNull();
                return owner!;
            });
        };
        // The notifications stand beside the page, whose panel's language they read from the visit that showed it.
        const show = (...toasts: Partial<Notification>[]) => {
            const shown = { toasts: toasts as Notification[] };
            document.dispatchEvent(new CustomEvent('inertia:navigate', { detail: { page: scenePage(shown) } }));
            return scene.show(shown);
        };

        it("is named by its title and described by its body, the server's HTML too", async () => {
            await show(
                { status: 'danger', title: 'Not saved', body: 'The post has changed.' },
                { status: 'info', title: 'Sent', bodyHtml: '<p>To <strong>mai@example.com</strong>.</p>' },
            );
            const region = await get('region', 'Notifications');
            expect(region.getAttribute('aria-keyshortcuts')).toBe('F6');
            expect(described(await toast('Not saved'))).toBe('The post has changed.');
            expect(described(await toast('Sent'))).toBe('To mai@example.com.');
            expect((await screen.findByText('mai@example.com')).tagName).toBe('STRONG');
            await scene.audit();
        });

        it("shows the ID that the server's log has of a failed request", async () => {
            await show({ status: 'danger', title: 'Not saved', requestId: '4bf92f' });
            expect((await toast('Not saved')).textContent).toContain('Request ID: 4bf92f');
            expect(screen.getByText('4bf92f').tagName).toBe('CODE');
            await scene.audit();
        });

        it('takes the focus with F6, the newest first, and closes with Escape or its button', async () => {
            await show({ status: 'info', title: 'Older' }, { status: 'info', title: 'Newer' });
            const newer = await toast('Newer');
            await press(document.body, 'F6');
            await waitFor(() => expect(document.activeElement).toBe(newer));
            await press(newer, 'Escape');
            await waitFor(() => expect(screen.queryByText('Newer')).toBeNull());
            await click(within(await toast('Older')).getByRole('button', { name: 'Close' }));
            await waitFor(() => expect(screen.queryByText('Older')).toBeNull());
        });

        it('forgets its undo as it closes, and offers again the one that the server kept', async () => {
            const undo = (id: string) => ({
                name: 'undo',
                label: 'Undo',
                runUrl: `/admin/comments/undo/${id}`,
                close: true,
                requiresConfirmation: false,
            });
            answers(() => '');
            await show({ status: 'success', title: 'Approved 2', actions: [undo('closed')] });
            await click(within(await toast('Approved 2')).getByRole('button', { name: 'Close' }));
            await waitFor(() =>
                expect(requests.map(({ method, url }) => [method, url])).toEqual([
                    ['delete', '/admin/comments/undo/closed'],
                ]),
            );
            await scene.clear();
            await show({ status: 'success', title: 'Approved 1', actions: [undo('picked')] });
            await click(await get('button', 'Undo'));
            const [run] = visits;
            expect([run.method, run.path]).toEqual(['post', '/admin/comments/undo/picked']);
            await waitFor(() => expect(screen.queryByText('Approved 1')).toBeNull());
            expect(requests, 'nothing is left to forget').toHaveLength(1);
            run.options.onHttpException?.({ status: 500, headers: {} } as never);
            await settle();
            expect(screen.queryByText('Approved 1')).toBeNull();
            run.options.onHttpException?.({ status: 500, headers: { 'halogen-undo': 'kept' } } as never);
            await find({ text: 'Approved 1' });
            await get('button', 'Undo');
        });
    });
}
