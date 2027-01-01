import { coverWindowBottom, type Notification, type PanelTenant, type TenantItem } from '@halogenhq/core';
import { registerHalogenElement } from '@halogenhq/core/registry';
import { HttpNetworkError } from '@inertiajs/core';
import { screen, waitFor, within } from '@testing-library/dom';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { tags } from '../elements';
import {
    announced,
    click,
    described,
    find,
    focus,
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
import { posts, records } from './posts';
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
        beforeEach(() => void vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(1440));
        const onPhone = () => vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
        const navigation = async () => within(await get('navigation', 'Navigation'));
        const banner = async () => within(await get('banner'));
        const toggle = async () => (await banner()).getByRole('button', { name: 'Toggle sidebar' });
        const current = async () =>
            (await navigation())
                .queryAllByRole('link')
                .filter((link) => link.getAttribute('aria-current') === 'page')
                .map(said);
        const send = async (name: string, to: string, more: object = {}) => {
            const visit = {
                id: 'visit-1',
                url: new URL(to, location.href),
                method: 'get',
                only: [],
                except: [],
                reset: [],
                ...more,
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
                for (const url of ['/admin?range=30d', '/admin/', '/admin/?range=30d']) {
                    await show({}, { url });
                    expect(await current(), url).toEqual(['Dashboard']);
                }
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

            it("draws an item's icon, and its active one on its page, but none for a child or a group", async () => {
                const [articles, comments] = newsroom.items;
                const items = [articles, { ...comments, activeIcon: 'newspaper' }];
                const groups = [{ ...newsroom, icon: 'newspaper', collapsible: true, items }];
                const icon = async (name: string) => {
                    const link = (await navigation()).getByRole('link', { name });
                    return waitFor(() => {
                        const drawing = link.querySelector('svg')?.innerHTML;
                        expect(drawing).toBeTruthy();
                        return drawing;
                    });
                };
                await show({ navigation: groups }, { url: '/admin/posts' });
                await icon('Dashboard');
                expect(await icon('Comments')).not.toBe(await icon('Articles'));
                const nav = await navigation();
                expect(nav.getByRole('link', { name: 'Categories' }).querySelector('svg')).toBeNull();
                const chevron = nav.getByRole('button', { name: 'Newsroom' }).querySelectorAll('svg');
                expect(chevron, 'which its chevron alone marks').toHaveLength(1);
                await show({ navigation: groups }, { url: '/admin/comments' });
                expect(await icon('Comments')).toBe(await icon('Articles'));
            });

            it('starts collapsed as the user left it', async () => {
                await show({ sidebar: { isCollapsed: true } });
                expect((await toggle()).getAttribute('aria-expanded')).toBe('false');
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

            it("leads home from its logo, to another site where the panel's home is one", async () => {
                const logo = async () =>
                    within(await get('complementary', 'Sidebar')).getByRole('link', { name: 'The Forge' });
                await show();
                await click(await logo());
                expect(visits.map(({ path }) => path)).toEqual(['/admin']);
                await show({ homeUrl: 'https://example.com/forge' });
                const outside = await logo();
                expect(outside.getAttribute('href')).toBe('https://example.com/forge');
                outside.addEventListener('click', (event) => event.preventDefault());
                await click(outside);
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

            it('takes its shortcut from a keyboard without Latin letters', async () => {
                await show();
                const button = await toggle();
                await press(document.body, 'и', { code: 'KeyB', ctrlKey: true });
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

            it('starts as its icons on a narrow desktop window, until the user opens it', async () => {
                vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(1100);
                await show();
                const button = await toggle();
                expect(button.getAttribute('aria-expanded')).toBe('false');
                await click(button);
                expect(button.getAttribute('aria-expanded')).toBe('true');
                await show({ sidebar: { isCollapsed: false } });
                expect((await toggle()).getAttribute('aria-expanded'), 'as they left it').toBe('true');
            });

            it('makes room for the assistant beside a narrow page, and comes back as the user left it', async () => {
                const assistant = { conversationsUrl: '/admin/assistant/conversations' };
                vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(1100);
                await show({ assistant, sidebar: { isCollapsed: false } }, { user: member });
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
                vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(1440);
                await show({ assistant }, { user: member });
                await open();
                expect(await isOpen(), 'a wide window has room for both').toBe('true');
            });
        });

        describe('has a heading, which', () => {
            const titles = () => screen.getAllByRole('heading', { level: 1 }).map(said);

            it('names the page that a slow visit goes to, and takes the focus as the visit lands', async () => {
                for (const [to, label] of [
                    ['/admin/comments', ['Comments']],
                    ['/admin', ['Dashboard']],
                    ['/admin/comments/1', []],
                ] as const) {
                    await show({}, { url: '/admin/posts' });
                    await get('heading', 'Posts');
                    await send('before', to);
                    await waitFor(() => expect(document.querySelector('[aria-busy="true"]')).not.toBeNull());
                    // The page that the visit leaves stays under it, hidden by a class.
                    expect(titles()).toEqual([...label, 'Posts']);
                    const page = { ...scenePage({ toasts: [] }), url: '/admin/posts' };
                    document.dispatchEvent(new CustomEvent('inertia:navigate', { detail: { type: 'visit', page } }));
                    await send('finish', to);
                    const heading = await get('heading', 'Posts');
                    await waitFor(() => expect(document.activeElement).toBe(heading));
                    expect(titles()).toEqual(['Posts']);
                }
            });

            it("stands beside a host's component, with the props that the page computed for it", async () => {
                registerHalogenElement('HeadingNote', tags.hook, () => import('../elements'));
                const hook = { hook: 'pageHeaderHeadingAfter', component: 'HeadingNote', propsKey: '0', props: null };
                await show({ renderHooks: [hook] }, { props: { pageHookProps: { 0: { text: '2 old links' } } } });
                await find({ text: '2 old links' });
                expect(visits).toEqual([]);
            });

            it("has the record's name over it on a page of the record's own, unless it says it", async () => {
                const at = (path: string) => `${location.origin}/admin/posts/1${path}`;
                const subNavigation = [
                    { label: 'View', url: at('') },
                    { label: 'Tags', url: at('/tags'), isActive: true },
                ];
                const trail = [
                    { title: 'Posts', url: '/admin/posts' },
                    { title: 'Rust in production', url: at('') },
                ];
                const named = async () => {
                    const header = (await get('heading')).closest<HTMLElement>('[data-halogen-page-header]')!;
                    return within(header).queryByText('Rust in production', { selector: 'p' }) !== null;
                };
                const related = { relation: { name: 'tags' }, subNavigation };
                const on = (title: string) =>
                    show(
                        {},
                        {
                            component: 'Halogen/Resources/Related',
                            url: '/admin/posts/1/tags',
                            props: {
                                ...related,
                                title,
                                resource: { ...posts, relationManagers: [] },
                                record: records[0],
                                breadcrumbs: [...trail, { title: 'Tags' }],
                            },
                        },
                    );
                await on('Tags');
                expect(await named()).toBe(true);
                await on('Tags of Rust in production');
                expect(await named()).toBe(false);
            });

            describe('scrolls under the top bar, where', () => {
                let report: (rect: { height: number; top: number }, isIntersecting?: boolean) => Promise<void>;
                beforeEach(() => {
                    const watching = new Set<IntersectionObserverCallback>();
                    vi.stubGlobal(
                        'IntersectionObserver',
                        class {
                            constructor(private readonly callback: IntersectionObserverCallback) {}
                            observe(target: Element) {
                                if (target.tagName === 'H1') watching.add(this.callback);
                            }
                            unobserve() {}
                            disconnect() {
                                watching.delete(this.callback);
                            }
                        },
                    );
                    report = async (boundingClientRect, isIntersecting = false) => {
                        const entry = { isIntersecting, boundingClientRect } as IntersectionObserverEntry;
                        for (const callback of watching) callback([entry], {} as IntersectionObserver);
                        await settle();
                    };
                });
                afterEach(() => vi.unstubAllGlobals());
                const under = { height: 28, top: -40 };
                const inView = { height: 28, top: 80 };
                const isNamed = async () => (await banner()).queryByText('Posts', { ignore: 'a, a *' }) !== null;

                it('a phone reads its text, which is no second heading', async () => {
                    onPhone();
                    await show();
                    expect(await isNamed()).toBe(false);
                    await report({ height: 28, top: 900 });
                    expect(await isNamed(), 'it is further down').toBe(false);
                    await report({ height: 0, top: 0 });
                    expect(await isNamed(), 'a slow visit hides it').toBe(false);
                    await report(under);
                    expect(await isNamed()).toBe(true);
                    expect(titles()).toEqual(['Posts']);
                    await report(inView, true);
                    expect(await isNamed()).toBe(false);
                });

                it("a phone finds the page's actions at its foot, and in the header again as it scrolls back", async () => {
                    onPhone();
                    const publish = { name: 'publish', label: 'Publish', requiresConfirmation: false };
                    await show({}, { page: 'view', headerActions: [publish] });
                    const inHeader = async () =>
                        (await get('button', 'Publish')).closest('[data-halogen-page-header]') !== null;
                    expect(await inHeader()).toBe(true);
                    await report(under);
                    expect(await inHeader()).toBe(false);
                    await report(inView, true);
                    expect(await inHeader()).toBe(true);
                });
            });
        });

        describe('has a side panel, which', () => {
            const width = (pixels: number) => vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(pixels);
            const discuss = async () => click(await get('button', 'Discussion'));
            const showPage = async (pixels: number) => {
                width(pixels);
                scene.answers(() => ({ messages: [], unread: 0, canPost: true }));
                const discussion = { url: '/admin/posts/1/discussion', canPost: true, latest: null };
                const assistant = { conversationsUrl: '/admin/assistant/conversations' };
                await show({ assistant }, { page: 'view', user: member, props: { discussion } });
                // Until its code has loaded, a button that opens nothing holds its place.
                await screen.findByRole('button', { name: 'Discussion', expanded: false }, { timeout: 5000 });
            };

            it('shows one part at a time, beside the page or over it on a phone', async () => {
                for (const [pixels, role] of [
                    [1440, 'region'],
                    [390, 'dialog'],
                ] as const) {
                    await showPage(pixels);
                    await discuss();
                    await get(role, 'Discussion');
                    await scene.audit();
                    // A phone's panel is modal, over the button that its shortcut stands for.
                    await click(screen.getByRole('button', { name: 'Open the assistant', hidden: true }));
                    await get(role, 'Assistant');
                    expect(screen.queryByRole(role, { name: 'Discussion' })).toBeNull();
                }
            });

            it('takes a phone whole and leaves a tablet its page, and gives the focus back as it closes', async () => {
                for (const [pixels, modal] of [
                    [390, 'true'],
                    [800, null],
                    [1440, null],
                ] as const) {
                    await showPage(pixels);
                    const button = await get('button', 'Discussion');
                    await focus(button);
                    await click(button);
                    const panel = await get(pixels === 1440 ? 'region' : 'dialog', 'Discussion');
                    expect(panel.getAttribute('aria-modal')).toBe(modal);
                    await waitFor(() => expect(panel.contains(document.activeElement)).toBe(true));
                    if (pixels === 1440) await click(within(panel).getByRole('button', { name: 'Close' }));
                    else await press(panel, 'Escape');
                    await waitFor(() => expect(screen.queryByRole('button', { name: 'Close' })).toBeNull());
                    await waitFor(() => expect(document.activeElement).toBe(button));
                }
            });

            it('takes the width that the user keys it to, which the browser keeps', async () => {
                await showPage(1440);
                await discuss();
                const panel = await get('region', 'Discussion');
                const before = parseInt(panel.style.width);
                const handle = await get('separator', 'Resize the side panel');
                expect(handle.getAttribute('aria-controls')).toBe(panel.id);
                await focus(handle);
                await press(handle, 'ArrowLeft');
                const { width: wider } = panel.style;
                expect(parseInt(wider)).toBeGreaterThan(before);
                await showPage(1440);
                await discuss();
                expect((await get('region', 'Discussion')).style.width).toBe(wider);
            });

            it('goes as a visit leaves the page that it covers, and stays beside any other', async () => {
                const land = async () => {
                    document.dispatchEvent(
                        new CustomEvent('inertia:navigate', {
                            detail: { page: scenePage({ toasts: [] }), type: 'visit' },
                        }),
                    );
                    await settle();
                };
                const isOpen = () => screen.queryByRole('heading', { name: 'Discussion' }) !== null;
                await showPage(390);
                await discuss();
                await get('dialog', 'Discussion');
                for (const quiet of [{ async: true }, { prefetch: true }, { method: 'post' }]) {
                    await send('before', '/admin/comments', quiet);
                    expect(isOpen()).toBe(true);
                }
                await send('before', '/admin/comments');
                expect(isOpen()).toBe(false);
                await discuss();
                await get('dialog', 'Discussion');
                await land();
                expect(isOpen()).toBe(false);
                await showPage(1440);
                await discuss();
                await get('region', 'Discussion');
                await send('before', '/admin/comments');
                await land();
                expect(isOpen()).toBe(true);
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
                expect(order[3].textContent, 'a user without a photo has their initials').toContain('LT');
                bar.getByRole('button', { name: 'Linh Tran linh@example.com' });
                await scene.audit();
                await click(order[3]);
                // WebKit would widen the bar's row by a menu inside it.
                expect((await get('banner')).contains(await get('menu'))).toBe(false);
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
                const line = () =>
                    document.querySelector('[data-halogen-environment="line"][data-halogen-color="warning"]');
                await show({ environment });
                const [name] = await find({ text: 'Environment: Staging' });
                expect(follows(name, (await banner()).getByRole('button', { name: 'Search' }))).toBe(true);
                expect(line()).not.toBeNull();
                await show({ environment, withoutTopbar: true }, { page: 'view' });
                const [beside] = await find({ text: 'Environment: Staging' });
                expect(follows(await crumbs(), beside)).toBe(true);
                expect(line()).not.toBeNull();
                const form = { columns: {}, components: [] };
                await show({ environment }, { component: 'Halogen/Auth/Login', props: { form, url: '/admin/login' } });
                await find({ text: 'Environment: Staging' });
                expect(line(), 'a guest sees it too').not.toBeNull();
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
                expect(button.textContent).toContain('LT');
                await get('button', /^Linh Tran ?linh@example.com$/);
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
                expect(follows(sidebar.getByRole('link', { name: /The Forge/ }), button)).toBe(true);
                expect(follows(button, sidebar.getByRole('navigation', { name: 'Navigation' }))).toBe(true);
                expect((await banner()).queryByRole('button', { name: /The Hammer/ })).toBeNull();
                await show({ tenant: { ...forge, name: 'The Hammer' }, withoutNavigation: true }, { user: member });
                await (await banner()).findByRole('button', { name: /The Hammer/ });
            });

            it("shows the tenant's label and name, or its initials beside the page, and never the brand's logo again", async () => {
                const shown = async (sidebar: object, tenant: object) => {
                    await show({ tenant: { ...forge, ...tenant }, sidebar }, { user: member });
                    const side = within(await get('complementary', 'Sidebar'));
                    const button = await side.findByRole('button', { name: /The Hammer/ });
                    expect(button.querySelector('img')).toBeNull();
                    return button.textContent;
                };
                const hammer = { name: 'The Hammer', avatarUrl: '/storage/logos/hammer.svg' };
                expect(await shown({}, hammer)).toMatch(/^\s*Current publication\s*The Hammer\s*$/);
                expect(await shown({ isCollapsed: true }, { ...hammer, label: undefined })).toContain('TH');
            });

            it("stands between the host's components, which leave with it", async () => {
                registerHalogenElement('MenuNote', tags.hook, () => import('../elements'));
                const renderHooks = [
                    { hook: 'tenantMenuBefore', component: 'MenuNote', props: { text: 'Before the menu' } },
                    { hook: 'tenantMenuAfter', component: 'MenuNote', props: { text: 'After the menu' } },
                ];
                await show({ tenant: forge, renderHooks }, { user: member });
                const trigger = await get('button', /The Forge/);
                const [[before], [after]] = [
                    await find({ text: 'Before the menu' }),
                    await find({ text: 'After the menu' }),
                ];
                expect([follows(before, trigger), follows(trigger, after)]).toEqual([true, true]);
                await show({ tenant: { ...forge, menu: undefined }, renderHooks }, { user: member });
                await get('navigation', 'Navigation');
                expect(screen.queryByRole('button', { name: /The Forge/ })).toBeNull();
                expect(screen.queryByText('Before the menu')).toBeNull();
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
            const UNSAVED = "The server didn't answer. Check whether it was saved before you try again.";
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

        it("opens the file that an action's run answers with over the page, and closes it", async () => {
            await show();
            const file = {
                name: 'fees-2026.pdf',
                type: 'application/pdf',
                viewer: 'pdf',
                url: '/admin/uploads/pdf?file=a',
                downloadUrl: '/storage/fees-2026.pdf?signature=a',
            };
            document.dispatchEvent(new CustomEvent('inertia:flash', { detail: { flash: { file } } }));
            const dialog = await get('dialog', 'fees-2026.pdf');
            expect((await within(dialog).findByTitle('fees-2026.pdf')).getAttribute('src')).toBe(file.url);
            const download = within(dialog).getByRole<HTMLAnchorElement>('link', { name: 'Download' });
            expect(download.getAttribute('href')).toBe(file.downloadUrl);
            await press(dialog, 'Escape');
            await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
        });

        it("shows the values that an action's run reveals, which stay until the user is done with them", async () => {
            const writeText = vi.fn(async () => {});
            Object.defineProperty(navigator, 'clipboard', { value: { writeText }, configurable: true });
            const values = [
                { label: 'URL', value: 'https://example.com/hooks/1' },
                { label: 'Signing secret', value: 'whsec_1' },
            ];
            const reveal = (more: object = {}) =>
                show({}, { props: { flash: { revealedValues: { title: 'Webhook added', values, ...more } } } });
            await reveal();
            const dialog = await get('dialog', 'Webhook added');
            within(dialog).getByText("Copy this now: it won't be shown again");
            expect(within(dialog).getByLabelText<HTMLInputElement>('URL').value).toBe(values[0].value);
            const secret = within(dialog).getByLabelText<HTMLInputElement>('Signing secret');
            expect([secret.value, secret.readOnly]).toEqual(['whsec_1', true]);
            await scene.audit();
            await click(within(dialog).getByRole('button', { name: 'Copy Signing secret' }));
            await find({ text: 'Copied to the clipboard' });
            expect(writeText).toHaveBeenCalledWith('whsec_1');
            await press(dialog, 'Escape');
            expect(screen.queryByRole('dialog', { name: 'Webhook added' })).not.toBeNull();
            await click(within(dialog).getByRole('button', { name: 'Done' }));
            await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
            await reveal({ description: 'Your server needs both' });
            within(await get('dialog', 'Webhook added')).getByText('Your server needs both');
        });

        it('marks its parts for a theme, with the state of each', async () => {
            const state = (part: Element | null | undefined) => part?.getAttribute('data-halogen-state');
            await show({ density: 'compact' }, { page: 'view', url: '/admin/categories/1' });
            const [bar, sidebar] = [await get('banner'), await get('complementary', 'Sidebar')];
            expect(bar.matches('[data-halogen-topbar]:has([data-halogen-breadcrumbs])')).toBe(true);
            expect(bar.closest('[data-halogen-layout]')?.getAttribute('data-halogen-density')).toBe('compact');
            expect([sidebar.hasAttribute('data-halogen-sidebar'), state(sidebar)]).toEqual([true, 'expanded']);
            const nav = await navigation();
            const item = (name: string) => nav.getByRole('link', { name }).closest('[data-halogen-navigation-item]');
            expect(state(item('Articles')?.closest('[data-halogen-navigation-group]'))).toBe('expanded');
            expect([state(item('Categories')), state(item('Articles'))]).toEqual(['active', 'inactive']);
            await click(await toggle());
            expect(state(sidebar)).toBe('collapsed');
            await show({ brandLogo: '/logo.svg', darkModeBrandLogo: '/logo-dark.svg' });
            const logos = [...(await get('complementary', 'Sidebar')).querySelectorAll('[data-halogen-brand-logo]')];
            expect(
                logos.map((logo) => [logo.getAttribute('data-halogen-brand-logo'), logo.getAttribute('src')]),
            ).toEqual([
                ['light', '/logo.svg'],
                ['dark', '/logo-dark.svg'],
            ]);
        });

        describe('has a sheet of its shortcuts, which', () => {
            const open = async () => {
                await navigation();
                await press(document.activeElement!, '?', { code: 'Slash', shiftKey: true });
                return within(await get('dialog', 'Keyboard shortcuts'));
            };
            const action = (name: string, label: string, keyBindings: string) =>
                ({ type: 'action', name, label, keyBindings, requiresConfirmation: false }) as const;

            it('names the keys of what can run here, on the row with the focus too', async () => {
                const table = {
                    ...posts.table,
                    recordActions: [action('approve', 'Approve', 'a')],
                };
                await show(
                    {},
                    {
                        resource: { table } as object,
                        headerActions: [
                            action('sync', 'Sync', 'mod+s'),
                            action('archive', 'Archive', 'mod+e'),
                            { ...action('review', 'Review', ''), keyBindings: undefined },
                        ],
                        props: {
                            actionStates: { sync: {}, archive: { disabled: true }, review: {} },
                        },
                    },
                );
                await focus(await get('link', 'Rust in production'));
                const sheet = await open();
                const everywhere = sheet.getByRole('region', { name: 'Everywhere' });
                expect(said(everywhere)).toMatch(/Open the command palette.*Control\+K/);
                expect(said(everywhere)).toMatch(/Toggle sidebar.*Control\+B/);
                const page = said(sheet.getByRole('region', { name: 'This page' }));
                expect(page).toMatch(/Sync.*Control\+S/);
                expect(page).toMatch(/Approve.*On the row that has the focus/);
                expect(page).not.toContain('Archive');
                expect(page, 'the palette runs it without a shortcut').not.toContain('Review');
            });

            it('leaves out what is disabled, though another action runs by the same name and keys', async () => {
                const table = { ...posts.table, recordActions: [action('approve', 'Approve', 'a')] };
                await show(
                    {},
                    {
                        resource: { table } as object,
                        headerActions: [action('approve-all', 'Approve', 'a')],
                        props: { actionStates: { 'approve-all': {} } },
                    },
                );
                await get('link', 'Rust in production');
                const page = said((await open()).getByRole('region', { name: 'This page' }));
                expect(page?.match(/Approve/g), 'no row has the focus').toHaveLength(1);
                expect(page).not.toContain('On the row that has the focus');
            });

            it('lists Enter only where a row opens its record', async () => {
                const rowsOf = async (table: object) => {
                    await show({}, { resource: { table: { ...posts.table, ...table } } as object });
                    await find({ text: 'Rust in production' });
                    return said((await open()).getByRole('region', { name: 'Rows of the table' }));
                };
                expect(await rowsOf({})).toContain("Open the row's record");
                expect(await rowsOf({ recordClick: 'select' })).not.toContain("Open the row's record");
            });

            it("lists the keys of a cell's input only beside a column that the user types in", async () => {
                const rowsOf = async (columns: object[]) => {
                    await show({}, { resource: { table: { ...posts.table, columns } } as object });
                    await get('link', 'Rust in production');
                    return said((await open()).getByRole('region', { name: 'Rows of the table' }));
                };
                const cell = /Save a cell and go to the one below or above.*Enter.*Shift\+Enter/;
                const [title] = posts.table.columns;
                expect(await rowsOf([title])).not.toMatch(cell);
                expect(await rowsOf([title, { ...title, component: 'TextInputColumn', name: 'status' }])).toMatch(cell);
            });

            it("lists a board's keys in place of a table's", async () => {
                const query = { sort: [], filters: {}, searchColumns: {}, page: 1, perPage: 10, layout: 'board' };
                const boardColumns = [{ value: 'draft', label: 'Draft', total: 2 }];
                const table = { ...posts.table, board: { column: 'status' } };
                await show({}, { resource: { table } as object, props: { query, boardColumns } });
                const sheet = await open();
                within(sheet.getByRole('region', { name: 'Cards of the board' })).getByText(
                    'Move to the column on the left',
                );
                expect(sheet.queryByRole('region', { name: 'Rows of the table' })).toBeNull();
            });

            it('opens on "?", lists what can run, turns single keys off, and closes on Escape', async () => {
                await show();
                await open();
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
        const show = (...toasts: Partial<Notification>[]) => showIn({}, ...toasts);
        const showIn = (panel: object, ...toasts: Partial<Notification>[]) => {
            const shown = { toasts: toasts as Notification[] };
            const page = scenePage(shown);
            Object.assign(page.props.panel as object, panel);
            document.dispatchEvent(new CustomEvent('inertia:navigate', { detail: { page } }));
            return scene.show(shown);
        };
        const action = (name: string, more: object) => ({ name, label: name, requiresConfirmation: false, ...more });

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

        it('shows a failure that repeats once, and another one of the same title beside it', async () => {
            const failure = { status: 'danger', title: 'Not saved' } as const;
            await show(failure, failure, { ...failure, body: 'The post is locked.' });
            await find({ text: 'The post is locked.' });
            expect(screen.getAllByText('Not saved')).toHaveLength(2);
        });

        it('is read out at once where it tells of a failure, and politely otherwise', async () => {
            const heard = new Set<string>();
            const listener = new MutationObserver(() => {
                for (const live of document.querySelectorAll('[aria-live]')) {
                    if (said(live)) heard.add(`${live.getAttribute('aria-live')}: ${said(live)}`);
                }
            });
            listener.observe(document.body, { subtree: true, childList: true, characterData: true });
            await show(
                { status: 'danger', title: 'Not saved', body: 'The post has changed.' },
                { status: 'success', title: 'Post saved' },
            );
            await waitFor(() =>
                expect([...heard]).toEqual(['assertive: Not saved. The post has changed.', 'polite: Post saved']),
            );
            listener.disconnect();
        });

        it("moves to a phone's top while a sheet covers its bottom", async () => {
            vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
            await show({ status: 'success', title: 'Undone' });
            await toast('Undone');
            const region = await get('region', 'Notifications');
            expect(region.dataset.side).toBe('bottom');
            const uncover = coverWindowBottom();
            await waitFor(() => expect(region.dataset.side).toBe('top'));
            uncover();
            await waitFor(() => expect(region.dataset.side).toBe('bottom'));
        });

        it("links to the panel's pages by a visit and to any other as the browser does, but never to a script", async () => {
            const follow = async (name: string) => {
                visits.length = 0;
                const link = await get<HTMLAnchorElement>('link', name);
                const stay = (event: Event) => event.preventDefault();
                window.addEventListener('click', stay);
                await click(link);
                window.removeEventListener('click', stay);
                return visits.map(({ path }) => path);
            };
            const post = action('View', { url: '/admin/posts/1' });
            const file = action('Download', { url: 'https://example.com/1.csv', openUrlInNewTab: true });
            const script = action('Open', { url: 'javascript:alert(1)' });
            await show({ status: 'info', title: 'Exported', actions: [post, file, script] });
            const download = await get<HTMLAnchorElement>('link', 'Download');
            expect([download.target, download.rel]).toEqual(['_blank', 'noopener noreferrer']);
            expect(screen.queryByText('Open')).toBeNull();
            await scene.audit();
            expect(await follow('View')).toEqual(['/admin/posts/1']);
            await waitFor(() => expect(screen.queryByText('Exported')).toBeNull());
            for (const [path, followed] of [
                ['', ['/posts/1']],
                ['/admin', []],
            ] as const) {
                await scene.clear();
                await showIn(
                    { path },
                    { status: 'info', title: 'Sent', actions: [action('View', { url: '/posts/1' })] },
                );
                expect(await follow('View')).toEqual(followed);
            }
        });

        it("runs a record's action, stays unless the action closes it, and says why the server refused", async () => {
            const run = (name: string) => action(name, { runUrl: `/admin/comments/7/actions/${name.toLowerCase()}` });
            await show({
                status: 'info',
                title: 'New comment',
                actions: [run('Approve'), { ...run('Spam'), close: true }],
            });
            await click(await get('button', 'Approve'));
            await toast('New comment');
            await click(await get('button', 'Spam'));
            await waitFor(() => expect(screen.queryByText('New comment')).toBeNull());
            expect(visits.map(({ method, path }) => [method, path])).toEqual([
                ['post', '/admin/comments/7/actions/approve'],
                ['post', '/admin/comments/7/actions/spam'],
            ]);
            visits[1].options.onError?.({ note: 'The note is required.' });
            await toast('The note is required.');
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
