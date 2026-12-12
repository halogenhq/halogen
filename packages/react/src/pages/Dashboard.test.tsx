// @vitest-environment jsdom
import type { DashboardProps, SharedProps } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { cleanup, render, screen, within } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import translations from '@halogenhq/core/lang/en.json';
import Dashboard from '@/pages/Dashboard';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(),
}));

afterEach(cleanup);

const props: DashboardProps = {
    dashboard: { title: 'Metrics', url: '/admin/insights/metrics', widgets: [] },
    breadcrumbs: [{ title: 'Insights', url: 'http://localhost/admin/insights' }, { title: 'Metrics' }],
    subNavigation: [
        { label: 'Metrics', url: 'http://localhost/admin/insights/metrics', isActive: true },
        { label: 'Reports', url: 'http://localhost/admin/insights/reports' },
    ],
} as unknown as DashboardProps;

describe('a dashboard in a cluster', () => {
    it("draws the cluster's sub-navigation beside its widgets and its breadcrumbs in the header", () => {
        vi.mocked(usePage).mockReturnValue({
            url: '/admin/insights/metrics',
            props: {
                panel: { path: '/admin', locale: 'en' },
                subNavigationBadges: { 'http://localhost/admin/insights/reports': { label: '3' } },
                translations,
            },
        } as unknown as ReturnType<typeof usePage>);
        render(<Dashboard {...props} />);
        const nav = screen.getByRole('navigation', { name: 'Pages' });
        expect(
            within(nav)
                .getAllByRole('link')
                .map((link) => link.textContent),
        ).toEqual(['Metrics', 'Reports3']);
        expect(within(nav).getByRole('link', { current: 'page' }).textContent).toBe('Metrics');

        const layout = Dashboard.layout({ ...props, translations } as unknown as DashboardProps & SharedProps);
        expect(layout.title).toBe('Metrics');
        expect(layout.breadcrumbs).toEqual([
            { title: 'Insights', href: 'http://localhost/admin/insights' },
            { title: 'Metrics', href: undefined },
        ]);
    });
});
