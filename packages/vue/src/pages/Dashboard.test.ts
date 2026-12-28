// @vitest-environment jsdom
import type { DashboardProps, SharedProps } from '@halogenhq/core';
import { customizeDashboard } from '@halogenhq/core/dashboard-layout';
import { fireEvent, screen, within } from '@testing-library/vue';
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
