// @vitest-environment jsdom
import type { DashboardProps, SharedProps } from '@halogenhq/core';
import { customizeDashboard } from '@halogenhq/core/dashboard-layout';
import { router } from '@inertiajs/vue3';
import { fireEvent, screen, within } from '@testing-library/vue';
import { afterEach, beforeEach, describe, expect, it, vi, type MockInstance } from 'vitest';
import { h, nextTick, type VNodeChild } from 'vue';
import { cleanup, render, showPage } from '@/test/draw';
import { after } from '@/test/after';
import { layoutOf as pageLayoutOf } from '@/test/layout';
import { PageActionsBar } from '@/components/patterns/page-header';
import Dashboard from '@/pages/Dashboard.vue';
import { english } from '@/test/catalog';

afterEach(cleanup);

const props: DashboardProps = {
    dashboard: { title: 'Metrics', url: '/admin/insights/metrics', widgets: [] },
    breadcrumbs: [{ title: 'Insights', url: 'http://localhost/admin/insights' }, { title: 'Metrics' }],
    subNavigation: [
        { label: 'Metrics', url: 'http://localhost/admin/insights/metrics', isActive: true },
        { label: 'Reports', url: 'http://localhost/admin/insights/reports' },
    ],
} as unknown as DashboardProps;

const layoutOf = (props: DashboardProps & SharedProps) => pageLayoutOf(Dashboard, props);

describe('a dashboard in a cluster', () => {
    it("draws the cluster's sub-navigation beside its widgets and its breadcrumbs in the header", async () => {
        showPage('/admin/insights/metrics', {
            panel: { path: '/admin', locale: 'en', catalogUrl: english },
            subNavigationBadges: { 'http://localhost/admin/insights/reports': { label: '3' } },
        });
        await render(() => h(Dashboard, props));
        const nav = screen.getByRole('navigation', { name: 'Pages' });
        expect(
            within(nav)
                .getAllByRole('tab')
                .map((tab) => tab.textContent?.trim()),
        ).toEqual(['Metrics', 'Reports 3']);
        expect(within(nav).getByRole('tab', { current: 'page' }).textContent?.trim()).toBe('Metrics');

        const layout = layoutOf({ ...props, panel: { catalogUrl: english } } as unknown as DashboardProps &
            SharedProps);
        expect(layout.title).toBe('Metrics');
        expect(layout.breadcrumbs).toEqual([
            { title: 'Insights', href: 'http://localhost/admin/insights' },
            { title: 'Metrics', href: undefined },
        ]);
    });
});

describe("a dashboard's remembered filters", () => {
    const KEY = 'halogen:dashboard:7:/admin';
    const RANGE = 'filters%5Brange%5D=30';
    let visit: MockInstance<typeof router.visit>;
    beforeEach(() => {
        visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
    });
    afterEach(() => {
        visit.mockRestore();
        localStorage.clear();
        window.history.replaceState(null, '', '/');
    });

    async function draw(url: string, dashboard: object, filterErrors?: Record<string, string>) {
        window.history.replaceState(null, '', url);
        showPage(url, { panel: { path: '/admin', locale: 'en', catalogUrl: english }, auth: { user: { id: 7 } } });
        const props = { dashboard: { title: 'Home', url: '/admin', widgets: [], ...dashboard }, filterErrors };
        await render(() => h(Dashboard, props as unknown as DashboardProps));
    }

    it('are what it last showed, which a link carries and a redirect to the bare page returns to', async () => {
        await draw(`/admin?${RANGE}&range=ignored`, { persistFilters: true });
        expect(visit).not.toHaveBeenCalled();
        expect(localStorage.getItem(KEY)).toBe(RANGE);
        cleanup();

        await draw('/admin', { persistFilters: true });
        expect(visit.mock.calls.map(([url]) => url)).toEqual([`/admin?${RANGE}`]);
        expect(localStorage.getItem(KEY)).toBe(RANGE);
    });

    it('leave out the ones that failed, and are none of a dashboard that keeps none', async () => {
        localStorage.setItem(KEY, RANGE);
        await draw('/admin?filters%5Brange%5D=never', { persistFilters: true }, { range: 'Pick a range.' });
        expect(localStorage.getItem(KEY)).toBe(RANGE);
        cleanup();

        await draw('/admin', {});
        expect(visit).not.toHaveBeenCalled();
        expect(localStorage.getItem(KEY)).toBeNull();
    });
});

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

    it("sits under the page header's title as a row of fields with Apply and Reset, and leaves the page's body to the widgets", async () => {
        mockPage();
        const props = page({ filters });
        expect(layoutOf(props).actions).toBeUndefined();
        await draw(layoutOf(props).headerFilters);
        const form = screen.getByRole('form', { name: 'Filters' });
        expect((within(form).getByRole('textbox', { name: 'Query' }) as HTMLInputElement).value).toBe('rust');
        expect(
            within(form)
                .getAllByRole('button')
                .map((button) => button.textContent),
        ).toEqual(['Apply', 'Reset']);
        expect(form.closest('[data-halogen-section], [data-halogen-card]')).toBeNull();
        // One line that wraps rather than the form's grid of whole rows.
        const fields = form.querySelector<HTMLElement>('[data-halogen-form]')!;
        expect(fields.className).toContain('flex-wrap');
        expect(fields.className).not.toMatch(/(^|\s)grid(\s|$)/);
        expect(form.className).not.toContain('justify-end');
        cleanup();

        const { container } = await render(() => h(Dashboard, props));
        expect(screen.queryByRole('form')).toBeNull();
        expect(container.querySelector('[data-halogen-section]')).toBeNull();
    });

    it("puts each filter's label inside its control, tied to it", async () => {
        mockPage();
        const options = [{ value: 'news', label: 'News' }];
        const day = { component: 'DateTimePicker', required: false, withoutTime: true };
        const components = [
            {
                component: 'DateRangePicker',
                label: 'Days',
                children: [
                    { ...day, name: 'from', label: 'From' },
                    { ...day, name: 'to', label: 'To' },
                ],
            },
            { component: 'Select', name: 'section', label: 'Section', required: false, searchable: true, options },
            { component: 'Select', name: 'period', label: 'Period', required: false, options },
            { component: 'TextInput', name: 'q', label: 'Query', required: false },
            { component: 'TextInput', name: 'code', label: 'Code', required: false, hint: 'Four letters' },
        ];
        await draw(layoutOf(page({ filters: { columns: {}, components } })).headerFilters);
        const form = screen.getByRole('form', { name: 'Filters' });
        for (const name of ['From', 'To', 'Section', 'Query']) {
            const control = await within(form).findByLabelText(name);
            expect(control.tagName, name).toBe('INPUT');
            expect(control.closest('[data-slot="input-group"]')?.querySelector('label')?.textContent, name).toBe(name);
        }
        const period = within(form).getByLabelText('Period');
        expect(period.tagName).toBe('BUTTON');
        expect(period.textContent).toContain('Period');
        // A hint keeps the line that it shares with the label.
        expect(within(form).getByLabelText('Code').closest('[data-slot="input-group"]')).toBeNull();
        expect(within(form).getByText('Four letters')).toBeTruthy();
    });

    it('gives a phone the Filters button in place of the row, so that the widgets start on the first screen', async () => {
        mockPage();
        vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
        await draw(layoutOf(page({ filters })).headerFilters);
        expect(screen.queryByRole('form')).toBeNull();
        // jsdom has no Web Animations, with which the sheet dims the page behind it as it rises.
        const animation = { finished: Promise.resolve(), currentTime: 0 };
        for (const method of ['cancel', 'pause', 'play', 'finish', 'addEventListener', 'removeEventListener'])
            Object.assign(animation, { [method]: () => {} });
        Element.prototype.animate = () => animation as unknown as Animation;
        try {
            await fireEvent.click(screen.getByRole('button', { name: /^Filters/ }));
            const sheet = await screen.findByRole('dialog', { name: 'Filters' });
            expect(sheet.dataset.presentation).toBe('sheet');
        } finally {
            delete (Element.prototype as Partial<Element>).animate;
        }
        vi.restoreAllMocks();
    });

    it('offers Reset only once a filter is set, and Apply always', async () => {
        await draw(layoutOf({ ...page({ filters }), filters: {} }).headerFilters);
        expect(screen.getByRole('button', { name: 'Apply' })).toHaveProperty('disabled', false);
        expect(screen.queryByRole('button', { name: 'Reset' })).toBeNull();
    });

    it('discards unapplied edits on Reset even when the server returns the same defaults', async () => {
        mockPage();
        const visit = vi.spyOn(router, 'get').mockImplementation(() => {});
        try {
            await draw(layoutOf(page({ filters })).headerFilters);
            await fireEvent.input(screen.getByRole('textbox'), { target: { value: 'draft' } });
            await fireEvent.click(screen.getByRole('button', { name: 'Reset' }));
            expect(visit).toHaveBeenCalledWith('/admin', { filters: {} }, expect.anything());
            expect(screen.getByRole('textbox')).toHaveProperty('value', 'rust');
        } finally {
            visit.mockRestore();
        }
    });

    it('preserves the modal trigger for focus restoration when applied values change', async () => {
        mockPage();
        const props = page({ filters, filtersInModal: true });
        const { rerender } = await draw(layoutOf(props).actions);
        const trigger = screen.getByRole('button', { name: /^Filters/ });
        await rerender(() => layoutOf({ ...props, filters: {} }).actions);
        expect(screen.getByRole('button', { name: 'Filters' })).toBe(trigger);
    });

    it("opens from a Filters button in the page header when they're in a modal", async () => {
        mockPage();
        await draw(layoutOf(page({ filters, filtersInModal: true })).actions);
        expect(screen.getByRole('button', { name: /^Filters/ })).not.toBeNull();
        expect(screen.queryByRole('form')).toBeNull();
    });

    // The header's toolbar measures the room the header gives it, so the button sits inside it, as a Discussion does.
    it("puts the Filters button in the header's toolbar beside the dashboard's actions", async () => {
        mockPage();
        const remove = { name: 'remove-bounced', label: 'Remove bounced readers', requiresConfirmation: true };
        const props = page({ filters, filtersInModal: true, headerActions: [remove] });
        await render(() => layoutOf({ ...props, actionStates: { 'remove-bounced': {} } } as typeof props).actions);
        const toolbar = await screen.findByRole('group', { name: 'Page actions' });
        expect(within(toolbar).getByRole('button', { name: /^Filters/ })).not.toBeNull();
        expect(within(toolbar).getByRole('button', { name: 'Remove bounced readers' })).not.toBeNull();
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
