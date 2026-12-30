// @vitest-environment jsdom
import type { DashboardProps, SharedProps } from '@halogenhq/core';
import { customizeDashboard } from '@halogenhq/core/dashboard-layout';
import { usePage } from '@inertiajs/react';
import { act, cleanup, render, screen } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import Dashboard from '@/pages/Dashboard';
import { PageActionsBar } from '@/components/patterns/page-header';
import { english } from '@/test/catalog';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(),
}));

afterEach(cleanup);

function layoutOf(props: DashboardProps & SharedProps) {
    const [, layout] = Dashboard.layout(props);
    return layout;
}

describe("a dashboard's filters", () => {
    const filters = {
        columns: {},
        components: [{ component: 'TextInput', name: 'q', label: 'Query', required: false }],
    };
    const page = (dashboard: object) =>
        ({
            dashboard: { title: 'Home', url: '/admin', widgets: [], ...dashboard },
            filters: { q: 'rust' },
            breadcrumbs: [],
            panel: { catalogUrl: english },
        }) as unknown as DashboardProps & SharedProps;

    function mockPage() {
        vi.mocked(usePage).mockReturnValue({
            url: '/admin',
            props: { panel: { path: '/admin', locale: 'en', catalogUrl: english } },
        } as unknown as ReturnType<typeof usePage>);
    }

    // Once the filters' code has loaded.
    async function draw(node: ReactNode) {
        const result = render(<>{node}</>);
        await act(() => vi.dynamicImportSettled());
        return result;
    }

    it('preserves the modal trigger for focus restoration when applied values change', async () => {
        mockPage();
        const props = page({ filters, filtersInModal: true });
        const { rerender } = await draw(layoutOf(props).actions);
        const trigger = screen.getByRole('button', { name: /^Filters/ });
        rerender(<>{layoutOf({ ...props, filters: {} }).actions}</>);
        expect(screen.getByRole('button', { name: 'Filters' })).toBe(trigger);
    });
});

describe("a dashboard that keeps layouts, in a phone's bar", () => {
    it('leaves Customize to the header, and has Done once the user customizes it', async () => {
        const dashboard = {
            title: 'Home',
            url: '/admin',
            widgets: [],
            layout: { url: '/admin/layout', hidden: [{ name: 'fees', component: 'StatsOverviewWidget' }] },
        };
        const props = { dashboard, panel: { catalogUrl: english } } as unknown as DashboardProps & SharedProps;
        vi.mocked(usePage).mockReturnValue({
            url: '/admin',
            props: { panel: { path: '/admin', locale: 'en', catalogUrl: english } },
        } as unknown as ReturnType<typeof usePage>);
        render(<PageActionsBar>{layoutOf(props).actions}</PageActionsBar>);
        expect(document.querySelector('[data-page-actions-bar]')!.childElementCount).toBe(0);
        await act(async () => customizeDashboard('/admin'));
        expect(screen.getByRole('button', { name: 'Done' })).toBeTruthy();
        act(() => customizeDashboard(undefined));
        expect(screen.queryByRole('button')).toBeNull();
    });
});
