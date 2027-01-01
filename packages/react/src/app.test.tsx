// @vitest-environment jsdom
import { visitOptions, type Action, type AssetModule, type RenderHookProps } from '@halogenhq/core';
import { registerHalogenComponent, registerHalogenElement, registerHalogenPage } from '@halogenhq/core/registry';
import type { Page, SharedPageProps } from '@inertiajs/core';
import { createInertiaApp, router, usePage } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { createElement, type ComponentType } from 'react';
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import AppLayout from '@/layouts/app-layout';
import AuthLayout from '@/layouts/auth-layout';
import { pages } from '@/lib/pages';
import { PanelProvider } from '@/lib/panel-context';
import type { CustomPage } from '@/lib/registry';
import { english } from '@/test/catalog';
import type { PageLayout } from '@/types';

// The app's entry starts Inertia as it loads: the test takes the options it starts it with, and the order of its boot.
const boot = vi.hoisted(() => [] as string[]);
vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    createInertiaApp: vi.fn(() => {
        boot.push('createInertiaApp');
        return Promise.resolve();
    }),
    usePage: vi.fn(),
}));
vi.mock('@halogenhq/core', async (original) => {
    const core = await original<typeof import('@halogenhq/core')>();
    return {
        ...core,
        trackVisits: () => (boot.push('trackVisits'), core.trackVisits()),
        followPage: () => (boot.push('followPage'), core.followPage()),
        followSession: (toasts: Parameters<typeof core.followSession>[0]) => (
            boot.push('followSession'),
            core.followSession(toasts)
        ),
        followVersion: (show: Parameters<typeof core.followVersion>[0]) => (
            boot.push('followVersion'),
            core.followVersion(show)
        ),
        followGateway: () => (boot.push('followGateway'), core.followGateway()),
        followElementVisits: () => (boot.push('followElementVisits'), core.followElementVisits()),
    };
});

type Resolve = (
    name: string,
    page: Page<SharedPageProps>,
) => Promise<ComponentType & { layout: (props: unknown) => PageLayout | PageLayout[1] }>;
let resolve: Resolve;
let defaultLayout: (name: string, page: unknown) => ComponentType | null | undefined;
let defaults: unknown;

beforeAll(async () => {
    await import('@/app');
    ({
        resolve,
        layout: defaultLayout,
        defaults,
    } = vi.mocked(createInertiaApp).mock.calls[0][0] as unknown as {
        resolve: Resolve;
        layout: typeof defaultLayout;
        defaults: unknown;
    });
});

// The props of the panel's layout, which a page's own `layout` names.
function panelLayout(layout: PageLayout | PageLayout[1]): PageLayout[1] {
    if (!Array.isArray(layout)) throw new Error('the page names no layout');
    expect(layout[0]).toBe(AppLayout);
    return layout[1];
}

const share: Action = { name: 'share-calendar', label: 'Share the calendar', requiresConfirmation: false };

const Calendar: CustomPage = () => <p>December</p>;
Calendar.layout = ({ title }) => ({
    title,
    breadcrumbs: [{ title: 'Calendar', href: '/admin/calendar' }],
    actions: <button type="button">Print</button>,
});
registerHalogenPage('CalendarPage', () => Promise.resolve({ default: Calendar }));
registerHalogenPage('PlainPage', () => Promise.resolve({ default: () => <p>Plain</p> }));

// As Inertia renders the page. `headerActions` and `extra` are the layout's props.
async function hostPage(name: string, headerActions: Action[], extra: object = {}) {
    const props = {
        title: 'Calendar',
        maxContentWidth: 'full',
        headerActions,
        actionStates: Object.fromEntries(headerActions.map((action) => [action.name, {}])),
        props: {},
        panel: { path: '/admin' },
        ...extra,
    };
    const component = await resolve(name, {
        component: name,
        props,
        url: '/admin/calendar',
    } as unknown as Page<SharedPageProps>);
    const layout = panelLayout(component.layout(props));
    await act(async () => {
        render(<header>{layout.actions}</header>);
    });
    return { component, layout, props };
}

beforeEach(() => {
    vi.mocked(usePage).mockReturnValue({
        url: '/admin/calendar',
        props: { panel: { path: '/admin', locale: 'en', catalogUrl: english } },
    } as unknown as ReturnType<typeof usePage>);
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('the app', () => {
    it('counts the visits and follows the page and the session before Inertia starts', () => {
        expect(boot).toEqual([
            'trackVisits',
            'followPage',
            'followSession',
            'followVersion',
            'followGateway',
            'followElementVisits',
            'createInertiaApp',
        ]);
    });

    it("sends core's headers with each visit", () => {
        expect(defaults).toEqual({ visitOptions });
    });
});

describe("a page's layout", () => {
    const panel = {
        path: '/admin',
        catalogUrl: english,
        loginField: 'email',
        navigation: [{ label: null, items: [] }],
    };
    const visit = async (component: string, props: object) => {
        const page = { component, url: '/admin', props: { panel, ...props } };
        const { layout } = await resolve(component, page as unknown as Page<SharedPageProps>);
        return { own: layout(page.props), fallback: defaultLayout(component, page) };
    };

    it('is the one that the page imports', async () => {
        const { own: login } = await visit('Halogen/Auth/Login', { form: { components: [] } });
        expect(login).toEqual([AuthLayout, expect.objectContaining({ title: 'Log in to your account' })]);

        const { own: activity } = await visit('Halogen/Activity/Index', {
            resource: { navigationLabel: 'Activity', table: {} },
        });
        expect(activity).toEqual([AppLayout, { title: 'Activity', docksActions: true }]);
    });

    it('waits for the messages that the page names, which word its first render', async () => {
        const messages = { 'auth.login.title': 'Đăng nhập', 'layout.direction': 'ltr' };
        const catalogUrl = `data:text/javascript,${encodeURIComponent(`export default ${JSON.stringify(messages)};`)}`;
        const { own } = await visit('Halogen/Auth/Login', {
            panel: { ...panel, catalogUrl },
            form: { components: [] },
        });
        expect(own).toEqual([AuthLayout, expect.objectContaining({ title: 'Đăng nhập' })]);
    });

    it('comes with the page without its code being asked for again', async () => {
        const load = vi.spyOn(pages, 'Halogen/Auth/ConfirmPassword');
        const props = { form: { components: [] } };
        await visit('Halogen/Auth/ConfirmPassword', props);
        await visit('Halogen/Auth/ConfirmPassword', props);
        expect(load).toHaveBeenCalledOnce();
    });

    it("is the panel's on a member's error page, and none on anyone else's", async () => {
        const error = { status: 404, message: '' };
        const { own, fallback } = await visit('Halogen/Error', { error, auth: { user: { name: 'Ada' } } });
        expect(own).toMatchObject({ title: 'Page not found' });
        expect(fallback).toBe(AppLayout);

        expect((await visit('Halogen/Error', { error, auth: { user: null } })).fallback).toBeNull();
    });
});

describe("a host's page", () => {
    it("keeps the server's header actions beside what its own layout gives", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const { layout } = await hostPage('CalendarPage', [share], { actionStates: { [share.name]: {} } });

        expect(layout.title).toBe('Calendar');
        expect(layout.breadcrumbs).toEqual([{ title: 'Calendar', href: '/admin/calendar' }]);
        expect(screen.getByRole('button', { name: 'Print' })).toBeTruthy();
        fireEvent.click(await screen.findByRole('button', { name: 'Share the calendar' }));
        expect(post).toHaveBeenCalledWith('/admin/calendar/actions/share-calendar', {}, expect.anything());
    });

    it('passes its title and content width, with no actions when the server gives none', async () => {
        const { layout } = await hostPage('PlainPage', []);

        expect(layout).toEqual({ title: 'Calendar', maxContentWidth: 'full', breadcrumbs: [], actions: undefined });
    });

    it('draws the breadcrumbs and the sub-navigation of the cluster that it joins, unless its layout gives its own', async () => {
        const cluster = {
            breadcrumbs: [{ title: 'Insights', url: 'http://localhost/admin/insights' }, { title: 'Calendar' }],
            subNavigation: [
                { label: 'Metrics', url: 'http://localhost/admin/insights/metrics' },
                { label: 'Calendar', url: 'http://localhost/admin/insights/calendar', isActive: true },
            ],
        };
        const { component: Plain, layout, props } = await hostPage('PlainPage', [], cluster);
        expect(layout.breadcrumbs).toEqual([
            { title: 'Insights', href: 'http://localhost/admin/insights' },
            { title: 'Calendar', href: undefined },
        ]);
        render(createElement(Plain as ComponentType<typeof props>, props));
        const nav = await screen.findByRole('navigation', { name: 'Pages' });
        expect(within(nav).getByRole('tab', { current: 'page' }).textContent).toBe('Calendar');
        expect(screen.getByText('Plain')).toBeTruthy();

        const own = await hostPage('CalendarPage', [], cluster);
        expect(own.layout.breadcrumbs).toEqual([{ title: 'Calendar', href: '/admin/calendar' }]);
    });

    it('is the same component on every visit, so that a visit back keeps it mounted', async () => {
        const first = await hostPage('PlainPage', []);
        const second = await hostPage('PlainPage', []);

        expect(second.component).toBe(first.component);
    });
});

describe("a host's page that doesn't render", () => {
    const navigation = [{ label: null, items: [{ label: 'Calendar', url: '/admin/calendar', activePattern: '' }] }];

    // As a member visits it.
    async function missingPage(name: string, assetModules: AssetModule[]) {
        window.history.replaceState(null, '', '/admin/calendar');
        const props = {
            panel: { path: '/admin', locale: 'en', catalogUrl: english, navigation, assetModules },
            auth: { user: { name: 'Ada' } },
        };
        vi.mocked(usePage).mockReturnValue({ url: '/admin/calendar', props } as unknown as ReturnType<typeof usePage>);
        const Component = await resolve(name, {
            component: name,
            props,
            url: '/admin/calendar',
        } as unknown as Page<SharedPageProps>);
        render(<Component />);
        return panelLayout(Component.layout(props));
    }

    it('is the panel’s error page, which offers to reload a page whose asset module failed to load', async () => {
        vi.spyOn(window, 'reportError').mockImplementation(() => {});
        const layout = await missingPage('ReportsPage', [{ url: '/build/missing-extensions.js' }]);

        expect(layout.title).toBe("This page didn't load");
        expect(layout.description).toBe("This part didn't load. Reload the page.");
        expect(screen.getByRole('button', { name: 'Reload page' })).toBeTruthy();
    });

    it('is not found for a page that no asset module registers', async () => {
        vi.spyOn(window, 'reportError').mockImplementation(() => {});
        const layout = await missingPage('ReportsPage', []);

        expect(layout.title).toBe('Page not found');
        expect(layout.description).toBe("This part didn't load. Reload the page.");
        expect(screen.getByRole('link', { name: 'Go to Dashboard' })).toBeTruthy();
    });

    it('says when the code of a registered page fails to load, and offers to load it again', async () => {
        vi.spyOn(window, 'reportError').mockImplementation(() => {});
        registerHalogenPage('BrokenPage', () => Promise.reject(new Error('404')));
        const layout = await missingPage('BrokenPage', []);

        expect(layout.title).toBe("This page didn't load");
        expect(layout.description).toBe("This part didn't load. Check your connection and try again.");
        expect(screen.queryByRole('link', { name: 'Go to Dashboard' })).toBeNull();
        const reload = vi.fn();
        vi.spyOn(window, 'location', 'get').mockReturnValue({ ...window.location, reload });
        fireEvent.click(screen.getByRole('button', { name: 'Reload page' }));
        expect(reload).toHaveBeenCalledOnce();
    });
});

it("loads the code of a page's custom element again on request", async () => {
    vi.spyOn(window, 'reportError').mockImplementation(() => {});
    const load = vi
        .fn()
        .mockRejectedValueOnce(new Error('offline'))
        .mockImplementation(async () => customElements.define('forge-map', class extends HTMLElement {}));
    registerHalogenElement('MapPage', 'forge-map', load);
    const props = { title: 'Map', props: {}, panel: { path: '/admin', locale: 'en', catalogUrl: english } };
    vi.mocked(usePage).mockReturnValue({ url: '/admin/map', props } as unknown as ReturnType<typeof usePage>);
    const MapPage: ComponentType<object> = await resolve('MapPage', {
        component: 'MapPage',
        props,
        url: '/admin/map',
    } as unknown as Page<SharedPageProps>);
    const { container } = await act(async () =>
        render(
            <PanelProvider>
                <MapPage {...props} />
            </PanelProvider>,
        ),
    );
    expect(screen.getByRole('alert').textContent).toContain("This part didn't load.");
    await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Try again' })));
    expect(container.querySelector('forge-map')).not.toBeNull();
});

describe("a page's render hooks", () => {
    it("wait for the code of a render hook's component, which renders with the page (UX-051)", async () => {
        let arrive: (() => void) | undefined;
        const ReadingTime = ({ props }: RenderHookProps<{ minutes: number }>) => <p>{props.minutes} min read</p>;
        registerHalogenComponent(
            'ReadingTime',
            () =>
                new Promise<{ default: typeof ReadingTime }>((done) => (arrive = () => done({ default: ReadingTime }))),
        );
        const props = {
            title: 'Calendar',
            props: {},
            panel: {
                path: '/admin',
                locale: 'en',
                catalogUrl: english,
                renderHooks: [{ hook: 'pageHeaderHeadingAfter', component: 'ReadingTime', props: { minutes: 6 } }],
            },
        };
        let isResolved = false;
        const resolving = resolve('PlainPage', {
            component: 'PlainPage',
            props,
            url: '/admin/calendar',
        } as unknown as Page<SharedPageProps>).then(() => (isResolved = true));

        await vi.waitFor(() => expect(arrive).toBeDefined());
        await new Promise((done) => setTimeout(done));
        expect(isResolved).toBe(false);
        arrive?.();
        await resolving;

        const { RenderHook } = await import('@/components/render-hook');
        vi.mocked(usePage).mockReturnValue({ component: 'PlainPage', props } as unknown as ReturnType<typeof usePage>);
        render(<RenderHook hook="pageHeaderHeadingAfter" />);
        expect(screen.getByText('6 min read')).toBeTruthy();
    });
});
