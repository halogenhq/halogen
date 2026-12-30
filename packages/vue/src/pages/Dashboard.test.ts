// @vitest-environment jsdom
import type { DashboardProps, SharedProps } from '@halogenhq/core';
import { customizeDashboard } from '@halogenhq/core/dashboard-layout';
import { screen } from '@testing-library/vue';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { h, nextTick, type VNodeChild } from 'vue';
import { cleanup, render, showPage } from '@/test/draw';
import { after } from '@/test/after';
import { layoutOf as pageLayoutOf } from '@/test/layout';
import { PageActionsBar } from '@/components/patterns/page-header';
import Dashboard from '@/pages/Dashboard.vue';
import { english } from '@/test/catalog';

afterEach(cleanup);

const layoutOf = (props: DashboardProps & SharedProps) => pageLayoutOf(Dashboard, props);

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
        showPage('/admin', { panel: { path: '/admin', locale: 'en', catalogUrl: english } });
    }

    // Once the filters' code has loaded.
    async function draw(node: VNodeChild) {
        const result = await render(() => node);
        await after(() => vi.dynamicImportSettled());
        return result;
    }

    it('preserves the modal trigger for focus restoration when applied values change', async () => {
        mockPage();
        const props = page({ filters, filtersInModal: true });
        const { rerender } = await draw(layoutOf(props).actions);
        const trigger = screen.getByRole('button', { name: /^Filters/ });
        await rerender(() => layoutOf({ ...props, filters: {} }).actions);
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
        showPage('/admin', { panel: { path: '/admin', locale: 'en', catalogUrl: english } });
        await render(() => h(PageActionsBar, () => layoutOf(props).actions as VNodeChild));
        expect(document.querySelector('[data-page-actions-bar]')!.childElementCount).toBe(0);
        customizeDashboard('/admin');
        await nextTick();
        expect(screen.getByRole('button', { name: 'Done' })).toBeTruthy();
        customizeDashboard(undefined);
        await nextTick();
        expect(screen.queryByRole('button')).toBeNull();
    });
});
