// @vitest-environment jsdom
import type { Action, SharedProps } from '@halogenhq/core';
import { registerHalogenPage } from '@halogenhq/core/registry';
import type { Page } from '@inertiajs/core';
import { createInertiaApp, router, usePage } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import type { ComponentType } from 'react';
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import translations from '../../../crates/halogen/resources/lang/en.json';
import type { CustomPage } from '@/lib/registry';
import type { LayoutProps } from '@/types';

// The app's entry starts Inertia as it loads: the test takes the options it starts it with.
vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    createInertiaApp: vi.fn(() => Promise.resolve()),
    usePage: vi.fn(),
}));

type Resolve = (
    name: string,
    page: Page<SharedProps>,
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

/** The page `name` as Inertia renders it, and the layout's props that it passes for `headerActions`. */
async function hostPage(name: string, headerActions: Action[]) {
    const props = { title: 'Calendar', maxContentWidth: 'full', headerActions, props: {}, panel: { path: '/admin' } };
    const component = await resolve(name, {
        component: name,
        props,
        url: '/admin/calendar',
    } as unknown as Page<SharedProps>);
    const layout = component.layout(props);
    await act(async () => {
        render(<header>{layout.actions}</header>);
    });
    return { component, layout };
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

describe("a host's page", () => {
    it("keeps the server's header actions beside what its own layout gives", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const { layout } = await hostPage('CalendarPage', [share]);

        expect(layout.title).toBe('Calendar');
        expect(layout.breadcrumbs).toEqual([{ title: 'Calendar', href: '/admin/calendar' }]);
        expect(screen.getByRole('button', { name: 'Print' })).toBeTruthy();
        fireEvent.click(await screen.findByRole('button', { name: 'Share the calendar' }));
        expect(post).toHaveBeenCalledWith('/admin/calendar/actions/share-calendar', {}, expect.anything());
    });

    it('passes its title and content width, with no actions when the server gives none', async () => {
        const { layout } = await hostPage('PlainPage', []);

        expect(layout).toEqual({ title: 'Calendar', maxContentWidth: 'full', actions: undefined });
    });

    it('is the same component on every visit, so that a visit back keeps it mounted', async () => {
        const first = await hostPage('PlainPage', []);
        const second = await hostPage('PlainPage', []);

        expect(second.component).toBe(first.component);
    });
});
