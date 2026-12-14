// @vitest-environment jsdom
import type { Action, RenderHookProps } from '@halogenhq/core';
import { registerHalogenComponent, registerHalogenPage } from '@halogenhq/core/registry';
import type { Page, SharedPageProps } from '@inertiajs/core';
import { createInertiaApp, router, usePage } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { createElement, type ComponentType } from 'react';
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import translations from '@halogenhq/core/lang/en.json';
import type { CustomPage } from '@/lib/registry';
import type { LayoutProps } from '@/types';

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
        trackRequests: () => (boot.push('trackRequests'), core.trackRequests()),
        followPage: () => (boot.push('followPage'), core.followPage()),
    };
});

type Resolve = (
    name: string,
    page: Page<SharedPageProps>,
) => Promise<ComponentType & { layout: (props: unknown) => LayoutProps }>;
let resolve: Resolve;

beforeAll(async () => {
    await import('@/app');
    ({ resolve } = vi.mocked(createInertiaApp).mock.calls[0][0] as unknown as { resolve: Resolve });
});

const share: Action = { name: 'share-calendar', label: 'Share the calendar', requiresConfirmation: false };

/** A page whose own `layout` gives breadcrumbs and an action of its own. */
const Calendar: CustomPage = () => <p>December</p>;
Calendar.layout = ({ title }) => ({
    title,
    breadcrumbs: [{ title: 'Calendar', href: '/admin/calendar' }],
    actions: <button type="button">Print</button>,
});
registerHalogenPage('CalendarPage', () => Promise.resolve({ default: Calendar }));
registerHalogenPage('PlainPage', () => Promise.resolve({ default: () => <p>Plain</p> }));

/** The page `name` as Inertia renders it, and the layout's props that it passes for `headerActions` and `extra`. */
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
    const layout = component.layout(props);
    await act(async () => {
        render(<header>{layout.actions}</header>);
    });
    return { component, layout, props };
}

beforeEach(() => {
    vi.mocked(usePage).mockReturnValue({
        url: '/admin/calendar',
        props: { panel: { path: '/admin', locale: 'en' }, translations },
    } as unknown as ReturnType<typeof usePage>);
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('the app', () => {
    it('counts the requests and follows the page before Inertia starts', () => {
        expect(boot).toEqual(['trackRequests', 'followPage', 'createInertiaApp']);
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

    /** The page `name` as a member visits it, with the panel's asset modules at `assetModules`. */
    async function missingPage(name: string, assetModules: string[]) {
        const props = {
            panel: { path: '/admin', locale: 'en', navigation, assetModules },
            auth: { user: { name: 'Ada' } },
            translations,
        };
        vi.mocked(usePage).mockReturnValue({ url: '/admin/calendar', props } as unknown as ReturnType<typeof usePage>);
        const Component = await resolve(name, {
            component: name,
            props,
            url: '/admin/calendar',
        } as unknown as Page<SharedPageProps>);
        render(<Component />);
        return Component.layout(props);
    }

    it('is the panel’s error page, which names the page and the asset module that failed to load', async () => {
        vi.spyOn(console, 'error').mockImplementation(() => {});
        const layout = await missingPage('ReportsPage', ['/build/missing-extensions.js']);

        expect(layout.title).toBe('Not found');
        expect(layout.description).toBe(
            "ReportsPage can't show, since the asset module /build/missing-extensions.js failed to load.",
        );
        expect(screen.getByRole('link', { name: 'Go to Dashboard' })).toBeTruthy();
    });

    it('names the page that no asset module registers', async () => {
        const layout = await missingPage('ReportsPage', []);

        expect(layout.description).toBe('No asset module registers ReportsPage, since the panel loads none.');
    });

    it('says when the code of a registered page fails to load', async () => {
        vi.spyOn(console, 'error').mockImplementation(() => {});
        registerHalogenPage('BrokenPage', () => Promise.reject(new Error('404')));
        const layout = await missingPage('BrokenPage', []);

        expect(layout.description).toBe('The code of BrokenPage failed to load. Reload the page to try again.');
    });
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
                renderHooks: [{ hook: 'pageHeaderHeadingAfter', component: 'ReadingTime', props: { minutes: 6 } }],
            },
            translations,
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
