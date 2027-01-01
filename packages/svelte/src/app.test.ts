// @vitest-environment jsdom
import { visitOptions, type Action, type AssetModule } from '@halogenhq/core';
import { registerHalogenComponent, registerHalogenElement, registerHalogenPage } from '@halogenhq/core/registry';
import { config, type Page, type SharedPageProps } from '@inertiajs/core';
import { createInertiaApp, router } from '@inertiajs/svelte';
import { fireEvent, screen, waitFor, within } from '@testing-library/svelte';
import type { Component } from 'svelte';
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import AppLayout from '@/layouts/app-layout.svelte';
import AuthLayout from '@/layouts/auth-layout.svelte';
import { pages } from '@/lib/pages';
import type { PageModule } from '@/lib/panel-app';
import { english } from '@/test/catalog';
import { page as shown } from '@/test/page.svelte';
import Plain from '@/test/plain.svelte';
import * as Calendar from '@/test/print.svelte';
import ReadingTime from '@/test/reading-time.svelte';
import { render } from '@/test/render';
import type { PageLayout } from '@/types';

// The app's entry starts Inertia as it loads: the test takes the options it starts it with, and the order of its boot.
const boot = vi.hoisted(() => [] as string[]);
vi.mock('@inertiajs/svelte', async (original) => {
    const { page } = await import('@/test/page.svelte');
    return {
        ...(await original<typeof import('@inertiajs/svelte')>()),
        createInertiaApp: vi.fn(() => {
            boot.push('createInertiaApp');
            return Promise.resolve();
        }),
        usePage: () => page,
    };
});
vi.mock('@halogenhq/core', async (original) => {
    const core = await original<typeof import('@halogenhq/core')>();
    return {
        ...core,
        cspNonce: 'abc',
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

type Options = {
    resolve: (name: string, page: Page<SharedPageProps>) => Promise<PageModule>;
    layout: (name: string, page: unknown) => Component | null | undefined;
    defaults: unknown;
    nonce?: string;
};
let options: Options;

beforeAll(async () => {
    boot.length = 0;
    await import('@/app');
    options = vi.mocked(createInertiaApp).mock.calls[0][0] as unknown as Options;
});

// The page that a response brings, which `usePage` answers.
async function visit(component: string, props: object, url = '/admin/calendar') {
    Object.assign(shown, { component, url, props: { errors: {}, auth: { user: null }, ...props } });
    const module = await options.resolve(component, shown as Page<SharedPageProps>);
    const layout = module.layout!(shown.props) as PageLayout | PageLayout[1];
    return { module, layout, fallback: options.layout(component, shown) };
}

// The props of the panel's layout, which a page's own `layout` names.
function panelLayout(layout: PageLayout | PageLayout[1]): PageLayout[1] {
    if (!Array.isArray(layout)) throw new Error('the page names no layout');
    expect(layout[0]).toBe(AppLayout);
    return layout[1];
}

const panel = {
    path: '/admin',
    locale: 'en',
    catalogUrl: english,
    loginField: 'email',
    navigation: [{ label: null, items: [] }],
};
const share: Action = { name: 'share-calendar', label: 'Share the calendar', requiresConfirmation: false };

registerHalogenPage('CalendarPage', () => Promise.resolve(Calendar as { default: Component }));
registerHalogenPage('PlainPage', () => Promise.resolve({ default: Plain }));

async function hostPage(name: string, headerActions: Action[], extra: object = {}) {
    const { module, layout } = await visit(name, {
        title: 'Calendar',
        maxContentWidth: 'full',
        headerActions,
        actionStates: Object.fromEntries(headerActions.map((action) => [action.name, {}])),
        props: {},
        panel,
        ...extra,
    });
    return { module, layout: panelLayout(layout) };
}

const draw = (component: Component<any>) => render(component, shown.props);

beforeEach(() => vi.spyOn(router, 'post').mockImplementation(() => {}));
afterEach(() => vi.restoreAllMocks());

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
        expect(options.defaults).toEqual({ visitOptions });
    });

    it("gives Inertia the page's nonce, without which a strict policy refuses its stylesheets", async () => {
        expect(options.nonce).toBe('abc');
        const { createInertiaApp: start } =
            await vi.importActual<typeof import('@inertiajs/svelte')>('@inertiajs/svelte');
        document.body.innerHTML = '<div id="app"></div>';
        const page = { component: 'Plain', url: '/', version: null, props: { errors: {} } } as unknown as Page;
        await start({ page, nonce: options.nonce, resolve: () => ({ default: Plain }), setup: () => {} });
        expect(config.get('nonce')).toBe('abc');
        const styles = [...document.head.querySelectorAll('style')].filter((style) =>
            style.textContent.includes('nprogress'),
        );
        expect(styles.map((style) => style.nonce)).toEqual(['abc']);
    });
});

describe("a page's layout", () => {
    it('is the one that the page imports', async () => {
        const { layout: login } = await visit('Halogen/Auth/Login', { panel, form: { components: [] } });
        expect(login).toEqual([AuthLayout, expect.objectContaining({ title: 'Log in to your account' })]);

        const { layout: activity } = await visit('Halogen/Activity/Index', {
            panel,
            resource: { navigationLabel: 'Activity', table: {} },
        });
        expect(activity).toEqual([AppLayout, { title: 'Activity', docksActions: true }]);
    });

    it('waits for the messages that the page names, which word its first render', async () => {
        const messages = { 'auth.login.title': 'Đăng nhập', 'layout.direction': 'ltr' };
        const catalogUrl = `data:text/javascript,${encodeURIComponent(`export default ${JSON.stringify(messages)};`)}`;
        const { layout } = await visit('Halogen/Auth/Login', {
            panel: { ...panel, catalogUrl },
            form: { components: [] },
        });
        expect(layout).toEqual([AuthLayout, expect.objectContaining({ title: 'Đăng nhập' })]);
    });

    it('comes with the page without its code being asked for again', async () => {
        const load = vi.spyOn(pages, 'Halogen/Auth/ConfirmPassword');
        await visit('Halogen/Auth/ConfirmPassword', { panel, form: { components: [] } });
        await visit('Halogen/Auth/ConfirmPassword', { panel, form: { components: [] } });
        expect(load).toHaveBeenCalledOnce();
    });

    it("is the panel's on a member's error page, and none on anyone else's", async () => {
        const error = { status: 404, message: '' };
        const { layout, fallback } = await visit('Halogen/Error', { panel, error, auth: { user: { name: 'Ada' } } });
        expect(layout).toMatchObject({ title: 'Page not found' });
        expect(fallback).toBe(AppLayout);

        expect((await visit('Halogen/Error', { panel, error })).fallback).toBeNull();
    });
});

describe("a host's page", () => {
    it("keeps the server's header actions beside what its own layout gives", async () => {
        const { layout } = await hostPage('CalendarPage', [share]);

        expect(layout.title).toBe('Calendar');
        expect(layout.breadcrumbs).toEqual([{ title: 'Calendar', href: '/admin/calendar' }]);
        const { default: Drawn } = await import('@/test/drawn.svelte');
        render(Drawn as Component<any>, { snippet: layout.actions });
        expect(screen.getByRole('button', { name: 'Print' })).toBeTruthy();
        fireEvent.click(await screen.findByRole('button', { name: 'Share the calendar' }));
        expect(router.post).toHaveBeenCalledWith('/admin/calendar/actions/share-calendar', {}, expect.anything());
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
        const { module, layout } = await hostPage('PlainPage', [], cluster);
        expect(layout.breadcrumbs).toEqual([
            { title: 'Insights', href: 'http://localhost/admin/insights' },
            { title: 'Calendar', href: undefined },
        ]);
        draw(module.default);
        const nav = await screen.findByRole('navigation', { name: 'Pages' });
        expect(within(nav).getByRole('tab', { current: 'page' }).textContent.trim()).toBe('Calendar');
        expect(screen.getByText('Plain')).toBeTruthy();

        const own = await hostPage('CalendarPage', [], cluster);
        expect(own.layout.breadcrumbs).toEqual([{ title: 'Calendar', href: '/admin/calendar' }]);
    });

    it('is the same component on every visit, so that a visit back keeps it mounted', async () => {
        const first = await hostPage('PlainPage', []);
        const second = await hostPage('PlainPage', []);
        expect(second.module.default).toBe(first.module.default);
    });
});

describe("a host's page that doesn't render", () => {
    const navigation = [{ label: null, items: [{ label: 'Calendar', url: '/admin/calendar', activePattern: '' }] }];

    // As a member visits it.
    async function missingPage(name: string, assetModules: AssetModule[]) {
        const { module, layout } = await visit(name, {
            panel: { ...panel, navigation, assetModules },
            auth: { user: { name: 'Ada' } },
        });
        draw(module.default);
        return panelLayout(layout);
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

    it('says when the code of a registered page fails to load', async () => {
        vi.spyOn(window, 'reportError').mockImplementation(() => {});
        registerHalogenPage('BrokenPage', () => Promise.reject(new Error('404')));
        const layout = await missingPage('BrokenPage', []);

        expect(layout.title).toBe("This page didn't load");
        expect(screen.queryByRole('link', { name: 'Go to Dashboard' })).toBeNull();
        expect(screen.getByRole('button', { name: 'Reload page' })).toBeTruthy();
    });
});

it("loads the code of a page's custom element again on request", async () => {
    vi.spyOn(window, 'reportError').mockImplementation(() => {});
    const load = vi
        .fn()
        .mockRejectedValueOnce(new Error('offline'))
        .mockImplementation(async () => customElements.define('forge-map', class extends HTMLElement {}));
    registerHalogenElement('MapPage', 'forge-map', load);
    const { module } = await visit('MapPage', { title: 'Map', props: {}, panel });
    const { container } = draw(module.default);
    expect((await screen.findByRole('alert')).textContent).toContain("This part didn't load.");
    fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
    await waitFor(() => expect(container.querySelector('forge-map')).not.toBeNull());
});

it("waits for the code of a render hook's component, which renders with the page", async () => {
    let arrive: (() => void) | undefined;
    registerHalogenComponent(
        'ReadingTime',
        () => new Promise<{ default: Component<any> }>((done) => (arrive = () => done({ default: ReadingTime }))),
    );
    const renderHooks = [{ hook: 'pageHeaderHeadingAfter', component: 'ReadingTime', props: { minutes: 6 } }];
    let isResolved = false;
    const resolving = visit('PlainPage', { title: 'Calendar', props: {}, panel: { ...panel, renderHooks } }).then(
        () => (isResolved = true),
    );
    await vi.waitFor(() => expect(arrive).toBeDefined());
    await new Promise((done) => setTimeout(done));
    expect(isResolved).toBe(false);
    arrive?.();
    await resolving;
});
