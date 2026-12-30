import type { RecordNavigation, Resource, ResourceRecord, SubNavigationItem } from '@halogenhq/core';
import { screen, waitFor, within } from '@testing-library/dom';
import { afterEach, describe, expect, it, vi } from 'vitest';
import {
    click,
    find,
    get,
    inVietnamese,
    press,
    recordVisits,
    said,
    sayVietnamese,
    server,
    settle,
    stage,
    tabTo,
    type,
} from './harness';
import { member, newsroom, panelPage } from './panel-page';
import { records } from './posts';
import type { DashboardScene, Mount } from './scene';

const at = (path: string) => `${location.origin}${path}`;
const recordPages: SubNavigationItem[] = [
    { label: 'View', icon: 'eye', url: at('/admin/posts/2') },
    { label: 'Comments', icon: 'message-square', url: at('/admin/posts/2/comments') },
    { label: 'Tags', icon: 'tags', url: at('/admin/posts/2/tags'), isActive: true },
];

// The page's trail, the links with their paths.
const crumbs = async () => {
    const trail = within(await get('navigation', 'Breadcrumb'));
    return trail.getAllByRole('listitem').map((item) => {
        const link = within(item).queryByRole<HTMLAnchorElement>('link');
        return link?.pathname && !link.ariaCurrent ? [said(item), link.pathname] : said(item);
    });
};
const pages = async () => within(await get('navigation', 'Pages'));
const tabs = async () => (await pages()).getAllByRole('tab').map(said);

export type PagesOptions = {
    // Renders each case's scene.
    mount: Mount;
};

// Registers a Vitest test for what a record's pages and a dashboard's have around their content: their title and trail,
// the pages beside them, the records on each side and the filters. The suite reads the visits that the panel asks
// Inertia's router for, and fails as `runCorpus` does, on a console error or an axe violation.
export function runPages({ mount }: PagesOptions): void {
    describe("a record's page", { timeout: 20_000 }, () => {
        const scene = panelPage(mount);
        const { show, visits } = scene;
        const wide = () => vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(1440);
        const onPhone = () => vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);

        describe('is titled', () => {
            it("by its record, under its resource's list", async () => {
                await show({}, { page: 'view' });
                await get('heading', 'Rust in production');
                expect(await crumbs()).toEqual([['Posts', '/admin/posts'], 'Rust in production', 'View']);
            });

            it("by what it creates, in the panel's language", async () => {
                await show(inVietnamese.panel, { page: 'create', resource: { modelLabel: 'bài viết' } });
                await get('heading', sayVietnamese('resources.pages.create.title', { label: 'bài viết' }));
            });

            it("by its lens, under the resource's list", async () => {
                const breadcrumbs = [{ title: 'Posts', url: '/admin/posts' }];
                const heading = { title: 'Top posts', breadcrumb: 'Top posts' };
                await show({}, { resource: { lens: 'top-posts', breadcrumbs }, props: { heading } });
                await get('heading', 'Top posts');
                expect(await crumbs()).toEqual([['Posts', '/admin/posts'], 'Top posts']);
            });
        });

        it("is created from its list's header, on a page or over the list", async () => {
            for (const simple of [false, true]) {
                await show({}, { props: { simple } });
                const create = await get<HTMLAnchorElement>('link', 'New post');
                expect(create.pathname).toMatch(/^\/admin\/posts/);
            }
        });

        describe('has the pages beside it, which', () => {
            const beside = (panel: object = {}, props: object = {}, url = '/admin/posts/2/tags') =>
                show(panel, {
                    page: 'view',
                    url,
                    record: records[1],
                    props: { subNavigation: recordPages, ...props },
                });

            it('are links in one tab list, whose open page is selected', async () => {
                await beside();
                const list = within(await get('tablist', 'Pages'));
                const links = list.getAllByRole('tab');
                expect(links.map((link) => link.getAttribute('href'))).toEqual(recordPages.map(({ url }) => url));
                const open = list.getByRole('tab', { selected: true });
                expect([said(open), open.getAttribute('aria-current')]).toEqual(['Tags', 'page']);
                await scene.audit();
                await click(list.getByRole('tab', { name: 'Comments' }));
                expect(visits.map(({ path }) => path)).toEqual(['/admin/posts/2/comments']);
            });

            it('take the focus by the arrows, which open none', async () => {
                await beside({ subNavigationPosition: 'top' });
                const tab = (name: string) => get('tab', name);
                await tabTo(await tab('Tags'));
                await press(await tab('Tags'), 'Home');
                expect(document.activeElement).toBe(await tab('View'));
                await press(await tab('View'), 'ArrowRight');
                expect(document.activeElement).toBe(await tab('Comments'));
                expect((await tab('Tags')).getAttribute('aria-selected')).toBe('true');
                expect(visits).toEqual([]);
            });

            it('stand in a column beside the page, or in a row over it on a phone or where the panel says', async () => {
                const lies = async () => {
                    const list = await get('tablist', 'Pages');
                    const position = list.closest('[data-halogen-sub-navigation]')!;
                    return [
                        position.getAttribute('data-halogen-sub-navigation'),
                        list.getAttribute('aria-orientation') ?? 'horizontal',
                    ];
                };
                wide();
                await beside();
                expect(await lies()).toEqual(['start', 'vertical']);
                await beside({ subNavigationPosition: 'end' });
                expect(await lies()).toEqual(['end', 'vertical']);
                await beside({ subNavigationPosition: 'top' });
                expect(await lies()).toEqual(['top', 'horizontal']);
                onPhone();
                await beside();
                expect(await lies()).toEqual(['start', 'horizontal']);
            });

            it('show what the server counts for each', async () => {
                await beside({}, { subNavigationBadges: { [recordPages[1].url]: { label: '2', color: 'warning' } } });
                expect(await tabs()).toEqual(['View', expect.stringMatching(/^Comments ?2$/), 'Tags']);
                await beside({}, { subNavigationBadges: {} });
                expect(await tabs()).toEqual(['View', 'Comments', 'Tags']);
            });

            it('keep the list that the user came from, but for the pages outside the record', async () => {
                const subNavigation = [...recordPages, { label: 'All posts', url: at('/admin/posts') }];
                await beside({}, { subNavigation }, '/admin/posts/2/tags?list=tab%3Ddraft');
                const links = (await pages()).getAllByRole('tab').map((tab) => tab.getAttribute('href'));
                expect(links.map((link) => link!.replace(location.origin, ''))).toEqual([
                    '/admin/posts/2?list=tab%3Ddraft',
                    '/admin/posts/2/comments?list=tab%3Ddraft',
                    '/admin/posts/2/tags?list=tab%3Ddraft',
                    '/admin/posts',
                ]);
            });

            it('are none of a record with a single page', async () => {
                await beside({}, { subNavigation: undefined });
                await get('heading', 'Async traits');
                expect(screen.queryByRole('navigation', { name: 'Pages' })).toBeNull();
            });
        });

        describe('leads to the records on each side in the list, which', () => {
            const FROM = '/admin/posts/2/edit?list=tab%3Ddraft';
            const between = (more: Partial<RecordNavigation> = {}) => ({
                previous: '3',
                next: '12',
                position: 2,
                total: 1430,
                ...more,
            });
            type Page = { page?: 'edit' | 'view'; url?: string; resource?: Partial<Resource> };
            const among = (recordNavigation: unknown, { page = 'edit', url = FROM, resource }: Page = {}) =>
                show({}, { page, url, resource, record: records[1], props: { recordNavigation } });
            const address = async (name: string) => (await get('link', name)).getAttribute('href');
            const place = () => screen.queryByRole('navigation', { name: 'Place in the list' });

            it('are links that keep the list and the page, beside the place of this one', async () => {
                await among(between());
                expect(await address('Previous record')).toBe('/admin/posts/3/edit?list=tab%3Ddraft');
                expect(await address('Next record')).toBe('/admin/posts/12/edit?list=tab%3Ddraft');
                within(place()!).getByText('2 of 1,430');
                // The group rounds the last of its parts, which a tooltip after them would be.
                const links = await get('link', 'Next record');
                expect(links.closest('[role=group]')!.lastElementChild).toBe(links);
                await scene.audit();
                await among(between({ next: null, total: null }), { page: 'view', url: '/admin/posts/2?list=' });
                expect(await address('Previous record')).toBe('/admin/posts/3?list=');
                const next = await get('button', 'Next record');
                expect(next.getAttribute('aria-disabled'), 'the list ends here').toBe('true');
            });

            it('open with K and J', async () => {
                await among(between({ previous: null }));
                await get('link', 'Next record');
                await press(document.body, 'k', { code: 'KeyK' });
                expect(visits).toEqual([]);
                await press(document.body, 'j', { code: 'KeyJ' });
                const [{ path, query }] = visits;
                expect([path, query.get('list')]).toEqual(['/admin/posts/12/edit', 'tab=draft']);
            });

            it('are asked for once the page shows, on a page that a list led to', async () => {
                const asked = () => visits.filter(({ options }) => options.only?.includes('recordNavigation')).length;
                await among(undefined);
                await waitFor(() => expect(asked()).toBe(1));
                await among(undefined, { url: '/admin/posts/2/edit' });
                await among(undefined, { resource: { withoutRecordNavigation: true } });
                await settle();
                expect(asked()).toBe(1);
            });

            it('are none in a list of one, or for a record that left the list', async () => {
                for (const neighbours of [between({ previous: null, next: null, position: 1, total: 1 }), null]) {
                    await among(neighbours);
                    await get('heading', /Async traits/);
                    expect(place()).toBeNull();
                }
            });
        });

        it('says in its place that it stopped working, and draws again as the user asks', async () => {
            let isBroken = true;
            const record: ResourceRecord = Object.defineProperty({ id: 1, title: 'Rust in production' }, 'status', {
                enumerable: true,
                get() {
                    if (isBroken) throw new Error('no status');
                    return 'published';
                },
            });
            const infolist = {
                columns: { default: 1 },
                components: [{ component: 'TextEntry', name: 'status', label: 'Status' }],
            } as unknown as Resource['infolist'];
            await show({}, { page: 'view', resource: { infolist }, record });
            await get('heading', 'This page stopped working');
            await get('heading', 'Rust in production');
            await get('navigation', 'Navigation');
            await click(await get('button', 'Try again'));
            await get('heading', 'This page stopped working');
            isBroken = false;
            await click(await get('button', 'Try again'));
            await find({ text: 'published' });
            expect(screen.queryByRole('heading', { name: 'This page stopped working' })).toBeNull();
        });
    });

    describe("a dashboard's page", { timeout: 20_000 }, () => {
        const scene = stage(mount);
        const visits = recordVisits();
        server();
        const KEY = 'filters[range]';

        afterEach(() => {
            localStorage.clear();
            history.replaceState(null, '', '/');
        });

        const show = async (dashboard: object, page: object = {}, url = '/admin') => {
            await scene.clear();
            history.replaceState(null, '', url);
            const user = { id: 7, name: 'Linh Tran', email: 'linh@example.com' };
            await scene.show({
                dashboard: { title: 'Home', url: '/admin', widgets: [], ...dashboard },
                data: {},
                props: { page: { auth: { user }, url, ...page } },
            } as unknown as DashboardScene);
        };
        const field = (more: object = {}) => ({
            component: 'TextInput',
            name: 'q',
            label: 'Query',
            required: false,
            ...more,
        });
        const filters = (...components: object[]) => ({ columns: {}, components });

        it("has its cluster's pages beside it, and the cluster in its trail", async () => {
            const url = at('/admin/insights/metrics');
            const reports = at('/admin/insights/reports');
            await show(
                { title: 'Metrics', url: '/admin/insights/metrics' },
                {
                    panel: { withoutTopbar: false },
                    breadcrumbs: [{ title: 'Insights', url: at('/admin/insights') }, { title: 'Metrics' }],
                    subNavigation: [
                        { label: 'Metrics', url, isActive: true },
                        { label: 'Reports', url: reports },
                    ],
                    subNavigationBadges: { [reports]: { label: '3' } },
                },
            );
            await get('heading', 'Metrics');
            expect(await tabs()).toEqual(['Metrics', expect.stringMatching(/^Reports ?3$/)]);
            expect(await crumbs()).toEqual([['Insights', '/admin/insights'], 'Metrics']);
        });

        describe('keeps its filters, which', () => {
            const range = (days: string) => `/admin?${new URLSearchParams({ [KEY]: days })}`;
            const restored = () => visits.map(({ query }) => query.get(KEY));

            it('come back on a visit to the bare address, as the user left them', async () => {
                await show({ persistFilters: true }, {}, `${range('30')}&range=ignored`);
                expect(visits).toEqual([]);
                await show({ persistFilters: true });
                await waitFor(() => expect(restored()).toEqual(['30']));
                expect(visits[0].query.size, 'the filters alone').toBe(1);
            });

            it('are not the ones that failed, nor any of a dashboard that keeps none', async () => {
                await show({ persistFilters: true }, {}, range('30'));
                await show({ persistFilters: true }, { filterErrors: { range: 'Pick a range.' } }, range('never'));
                await show({ persistFilters: true });
                await waitFor(() => expect(restored()).toEqual(['30']));
                await show({});
                await show({ persistFilters: true });
                await settle();
                expect(restored(), 'a dashboard that keeps none forgets them').toEqual(['30']);
            });
        });

        describe('has filters, which', () => {
            const form = async () => within(await get('form', 'Filters'));

            it('stand in a row under its title, each named, with Apply and Reset', async () => {
                const day = { component: 'DateTimePicker', required: false, withoutTime: true };
                const options = [{ value: 'news', label: 'News' }];
                const components = [
                    {
                        component: 'DateRangePicker',
                        label: 'Days',
                        children: [
                            { ...day, name: 'from', label: 'From' },
                            { ...day, name: 'to', label: 'To' },
                        ],
                    },
                    { component: 'Select', name: 'period', label: 'Period', required: false, options },
                    field({ hint: 'Four letters' }),
                ];
                await show({ filters: filters(...components) }, { filters: { q: 'rust' } });
                const row = await form();
                expect((await row.findByLabelText<HTMLInputElement>('Query')).value).toBe('rust');
                for (const name of ['From', 'To', 'Period']) await row.findByLabelText(name);
                row.getByText('Four letters');
                row.getByRole('button', { name: 'Apply' });
                row.getByRole('button', { name: 'Reset' });
                await scene.audit();
            });

            it('apply together, and drop what the user typed on Reset', async () => {
                await show({ filters: filters(field()) }, { filters: { q: 'rust' } });
                const input = await (await form()).findByRole<HTMLInputElement>('textbox', { name: 'Query' });
                await type(input, 'zig');
                await click((await form()).getByRole('button', { name: 'Apply' }));
                expect(visits.map(({ path, query }) => [path, query.get('filters[q]')])).toEqual([['/admin', 'zig']]);
                visits.length = 0;
                await click((await form()).getByRole('button', { name: 'Reset' }));
                expect(visits.map(({ path, query }) => [path, query.size])).toEqual([['/admin', 0]]);
                // The server answers with the same defaults.
                expect((await (await form()).findByRole<HTMLInputElement>('textbox')).value).toBe('rust');
            });

            it('offer Reset only once one is set', async () => {
                await show({ filters: filters(field()) });
                (await form()).getByRole('button', { name: 'Apply' });
                expect((await form()).queryByRole('button', { name: 'Reset' })).toBeNull();
            });

            it("open from a button beside the page's actions, where the dashboard says or on a phone", async () => {
                const archive = { name: 'archive', label: 'Archive', requiresConfirmation: true };
                await show({ filters: filters(field()), filtersInModal: true, headerActions: [archive] });
                const bar = within(await get('group', 'Page actions'));
                expect(screen.queryByRole('form')).toBeNull();
                bar.getByRole('button', { name: 'Archive' });
                await click(bar.getByRole('button', { name: /^Filters/ }));
                await within(await get('dialog', 'Filters')).findByRole('textbox', { name: 'Query' });
                await scene.audit();
                vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
                await show({ filters: filters(field()) });
                await get('button', /^Filters/);
                expect(screen.queryByRole('form')).toBeNull();
            });
        });
    });
    describe('the home of a panel without a dashboard', { timeout: 20_000 }, () => {
        const scene = panelPage(mount);
        const home = (props: object, panel: object = { navigation: [] }, user = member) =>
            scene.show(panel, { component: 'Halogen/Dashboard', url: '/admin', user, props });
        const main = async () => (await get('heading', 'Dashboard')).closest('main')!;

        it('starts an empty panel with its commands to copy, and the file of who may log in', async () => {
            const guide = {
                resourceCommand: 'make resource Product',
                dashboardCommand: 'make dashboard Overview',
                accessFile: 'app/access.txt',
                docsUrl: 'https://example.com/quickstart',
            };
            const local = 'Until you change it, only local development is open.';
            const writeText = vi.fn(() => Promise.resolve());
            vi.stubGlobal('navigator', { ...navigator, clipboard: { writeText } });
            await home({ guide });
            await get('heading', 'Add your first resource');
            for (const text of [guide.resourceCommand, guide.dashboardCommand, guide.accessFile]) {
                await click(await get('button', `Copy ${text}`));
                expect(writeText).toHaveBeenLastCalledWith(text);
            }
            expect((await get('link', 'Read the docs')).getAttribute('href')).toBe(guide.docsUrl);
            expect(screen.queryByText(local)).toBeNull();
            await scene.audit();
            vi.unstubAllGlobals();
            await home({ guide: { ...guide, isLocal: true } });
            await find({ text: local });
        });

        it("leads to the menu's pages under their groups, with New only where the user may create", async () => {
            const staff = { label: 'Staff', url: '/admin/staff', activePattern: '/admin/staff*' };
            const navigation = [
                { ...newsroom, items: newsroom.items.slice(1) },
                { label: 'Team', items: [staff] },
            ];
            await home(
                {},
                { navigation, creatableResources: [{ modelLabel: 'comment', url: '/admin/comments/create' }] },
            );
            const links = async (group: string) =>
                within(await get('region', group))
                    .getAllByRole<HTMLAnchorElement>('link')
                    .map((link) => [link.ariaLabel ?? said(link), link.pathname]);
            expect(await links('Newsroom')).toEqual([
                ['Comments', '/admin/comments'],
                ['New comment', '/admin/comments/create'],
            ]);
            expect(await links('Team')).toEqual([['Staff', '/admin/staff']]);
            expect(screen.queryByRole('region', { name: 'Recently opened' })).toBeNull();
            expect(screen.queryByText('Add your first resource')).toBeNull();
            await scene.audit();
        });

        it("lists the records that the user opened last with when, and none of another user's", async () => {
            const panel = { navigation: [newsroom] };
            vi.useFakeTimers({ toFake: ['Date'] });
            try {
                const now = Date.now();
                for (const [index, minutes] of [
                    [0, 120],
                    [1, 2],
                ]) {
                    vi.setSystemTime(now - minutes * 60_000);
                    const record = records[index];
                    await scene.show(panel, { page: 'view', url: `/admin/posts/${record.id}`, user: member, record });
                    await get('heading', String(record.title));
                    await waitFor(() => expect(JSON.stringify(localStorage)).toContain(record.title));
                }
                vi.setSystemTime(now);
                await home({}, panel);
                const recent = within(await get('region', 'Recently opened')).getAllByRole<HTMLAnchorElement>('link');
                expect(recent.map((link) => [link.pathname, said(link.querySelector('time'))])).toEqual([
                    ['/admin/posts/2', '2 minutes ago'],
                    ['/admin/posts/1', '2 hours ago'],
                ]);
                await home({}, panel, { ...member, id: 2 });
                await get('region', 'Newsroom');
                expect(screen.queryByRole('region', { name: 'Recently opened' })).toBeNull();
            } finally {
                vi.useRealTimers();
            }
        });

        it('names each resource that a policy hides, and the method to check', async () => {
            await home({
                hiddenResources: [{ label: 'Products', policyMethod: 'ProductPolicy::viewAny()' }, { label: 'Brands' }],
            });
            expect((await find({ text: 'ProductPolicy::viewAny()' }))[0].tagName).toBe('CODE');
            expect(
                within(await main())
                    .getAllByRole('listitem')
                    .map(said),
            ).toEqual([
                'Products is hidden from you. Check ProductPolicy::viewAny().',
                'Brands is hidden from you. No policy allows it.',
            ]);
        });

        it('says that there is nothing to open', async () => {
            await home({});
            await find({ text: 'Nothing to open here yet.' });
            expect(within(await main()).queryByRole('link')).toBeNull();
        });
    });

    describe('an error page', { timeout: 20_000 }, () => {
        const scene = panelPage(mount);
        const error = (status: number, message = '') => ({ status, message });
        const fail = async (
            props: object,
            panel: object = {},
            user: typeof member | null = member,
            url = '/admin/x',
        ) => {
            history.replaceState(null, '', url);
            await scene.show(
                { loginUrl: '/admin/login', ...panel },
                { component: 'Halogen/Error', url, user, props: { error: error(404), ...props } },
            );
        };
        const drafts = [
            { items: [{ label: 'My drafts', url: '/write/forge/drafts', activePattern: '/write/forge/drafts*' }] },
        ];
        afterEach(() => history.replaceState(null, '', '/'));

        it('leads a user to the home that they have', async () => {
            const forge = { name: 'The Forge', url: '/write/forge' };
            for (const [name, path, panel] of [
                ['Go to Dashboard', '/admin', { tenant: null }],
                ['Go to Dashboard', '/', { path: '', tenant: null }],
                [
                    'Go to My drafts',
                    '/write/forge/drafts',
                    { path: '/write/forge', homeUrl: '/write/forge/drafts', navigation: drafts, tenant: forge },
                ],
                ['Go to The Forge', '/write', { path: '/write', homeUrl: null, tenant: null, navigation: [] }],
            ] as const) {
                await fail({}, panel);
                expect((await get<HTMLAnchorElement>('link', name)).pathname).toBe(path);
                expect(screen.queryByRole('link', { name: 'Log in' })).toBeNull();
            }
        });

        it('leads from a missing record to its list, which its trail names too', async () => {
            await fail({}, { path: '/write/forge', navigation: drafts }, member, '/write/forge/drafts/999999');
            expect((await get<HTMLAnchorElement>('link', 'Go to My drafts')).pathname).toBe('/write/forge/drafts');
            expect((await crumbs())[0]).toEqual(['My drafts', '/write/forge/drafts']);
        });

        it('tells a member why in the panel, whose menu may be empty', async () => {
            await fail({ error: error(403, 'Only editors publish posts.') }, { navigation: [] });
            await get('heading', 'No access');
            await get('banner');
            expect(screen.getAllByText('Only editors publish posts.')).toHaveLength(1);
            await scene.audit();
        });

        it("tells a guest why on a page of the panel's brand, and offers the login", async () => {
            await fail({ error: error(410, 'The link expired.') }, {}, null);
            const page = await get('main');
            expect(page.hasAttribute('data-halogen-auth-page')).toBe(true);
            within(page).getByRole('heading', { level: 1, name: 'Expired' });
            within(page).getByText('The link expired.');
            expect(said(page)).toContain('The Forge');
            expect(within(page).getByRole<HTMLAnchorElement>('link', { name: 'Log in' }).pathname).toBe('/admin/login');
            expect(screen.queryByRole('link', { name: /^Go to / })).toBeNull();
            await scene.audit();
            await fail({}, { brandLogo: '/logo.svg' }, null);
            expect((await get('img', 'The Forge')).getAttribute('src')).toBe('/logo.svg');
        });

        it('names the policy to check where the server does, as code', async () => {
            const denial = { label: 'Products', policyMethod: 'ProductPolicy::view_any' };
            await fail({ error: error(403, 'This action is unauthorized.'), denial });
            const [method] = await find({ text: 'ProductPolicy::view_any' });
            expect(method.tagName).toBe('CODE');
            expect(said(method.parentElement)).toBe('Products is hidden from you. Check ProductPolicy::view_any.');
        });

        it("gives the ID that the server's log has of a failure, and a way on before Try again", async () => {
            for (const user of [null, member]) {
                await fail({ error: error(500, 'Server Error'), requestId: '4bf92f' }, {}, user);
                const [id] = await find({ text: '4bf92f' });
                expect(id.tagName).toBe('CODE');
                expect(said(id.parentElement)).toBe('Try again later. Request ID: 4bf92f');
                const way = await get('link', user ? 'Go to Dashboard' : 'Log in');
                const retry = await get('button', 'Try again');
                expect(way.compareDocumentPosition(retry) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
            }
        });
    });
}
