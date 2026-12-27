// @vitest-environment jsdom
import { customizeDashboard } from '@halogenhq/core/dashboard-layout';
import { screen } from '@testing-library/svelte';
import { expect, it, vi } from 'vitest';
import DashboardActions from '@/components/dashboard/dashboard-actions.svelte';
import { PageActionsBar } from '@/components/patterns/page-header';
import { act, render, showPage } from '@/test/draw.svelte';
import { part } from '@/test/parts';

vi.mock('@inertiajs/svelte', async (original) => {
    const { page } = await import('@/test/page.svelte');
    return { ...(await original<typeof import('@inertiajs/svelte')>()), usePage: () => page };
});

it("leaves Customize to the header rather than a phone's bar, which has Done once the user customizes it", async () => {
    const hidden = [{ name: 'fees', component: 'StatsOverviewWidget' }];
    const dashboard = { title: 'Home', url: '/admin', widgets: [], layout: { url: '/admin/layout', hidden } };
    showPage('/admin', { dashboard });
    await render(() => part(PageActionsBar, {}, part(DashboardActions)));
    expect(document.querySelector('[data-page-actions-bar]')!.childElementCount).toBe(0);
    await act(() => customizeDashboard('/admin'));
    expect(screen.getByRole('button', { name: 'Done' })).toBeTruthy();
    await act(() => customizeDashboard(undefined));
    expect(screen.queryByRole('button')).toBeNull();
});
