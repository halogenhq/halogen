import { router } from '@inertiajs/core';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { wordsOf } from '../test/words';
import type { Dashboard, Widget } from './contract.gen';
import {
    addWidget,
    arrangeDashboard,
    layoutWrite,
    moveWidget,
    orderWidgets,
    removeWidget,
    resetDashboard,
    resizeWidget,
    widgetLabel,
    widthChoices,
    type LayoutChange,
} from './dashboard-layout';

const widget = (name: string, more: Partial<Widget> = {}): Widget => ({ name, component: 'ChartWidget', ...more });

const dashboard: Dashboard = {
    v: 1,
    title: 'Home',
    url: '/admin',
    columns: { default: 1, lg: 2 },
    widgets: [widget('revenue', { columnSpan: { default: 'full' } }), widget('orders'), widget('fees')],
    layout: { url: '/admin/layout', hidden: [widget('writers')] },
};

const names = ({ widgets, layout }: Dashboard) => [
    widgets.map(({ name }) => name).join(' '),
    layout!.hidden.map(({ name }) => name).join(' '),
];

describe('a change', () => {
    it.each<[string, LayoutChange, string, string]>([
        [
            'orders the widgets, those without a place last',
            orderWidgets(['fees', 'orders']),
            'fees orders revenue',
            'writers',
        ],
        ['moves one earlier', moveWidget('fees', -1), 'revenue fees orders', 'writers'],
        ['moves one later', moveWidget('revenue', 1), 'orders revenue fees', 'writers'],
        ['leaves the last one last', moveWidget('fees', 1), 'revenue orders fees', 'writers'],
        ['removes one', removeWidget('orders'), 'revenue fees', 'writers orders'],
        ['adds one at the end', addWidget('writers'), 'revenue orders fees writers', ''],
        ['knows no other name', addWidget('orders'), 'revenue orders fees', 'writers'],
    ])('%s', (_, change, shown, hidden) => {
        expect(names(change(dashboard))).toEqual([shown, hidden]);
        expect(names(dashboard)).toEqual(['revenue orders fees', 'writers']);
    });

    it('writes the width of the widget that it resizes alone', () => {
        expect(layoutWrite(dashboard, resizeWidget('orders', 'full')(dashboard))).toEqual({
            widgets: [{ name: 'revenue' }, { name: 'orders', columnSpan: 'full' }, { name: 'fees' }],
            hidden: ['writers'],
        });
        expect(layoutWrite(dashboard, addWidget('writers')(dashboard)).widgets.at(-1)).toEqual({ name: 'writers' });
    });
});

describe('a write', () => {
    const put = vi.spyOn(router, 'put');
    const destroy = vi.spyOn(router, 'delete');
    beforeEach(() => {
        put.mockReset().mockImplementation(() => {});
        destroy.mockReset().mockImplementation(() => {});
    });
    // The turn of `afterVisits` ends a task later.
    const settle = () => new Promise((resolve) => setTimeout(resolve, 5));

    it('asks for the data of the widget that it adds alone, and shows it at once', async () => {
        arrangeDashboard(() => dashboard, addWidget('writers'), {});
        await settle();
        const [url, , options] = put.mock.lastCall!;
        expect(url).toBe('/admin/layout');
        expect(options!.only).toEqual(['dashboard', 'widget:writers']);
        const shown = (options!.optimistic as (props: object) => { dashboard: Dashboard })({}).dashboard;
        expect(names(shown)).toEqual(['revenue orders fees writers', '']);
        expect(shown.layout!.isCustomized).toBe(true);

        arrangeDashboard(() => dashboard, removeWidget('fees'), {});
        await settle();
        expect(put.mock.lastCall![2]!.only).toEqual(['dashboard']);
    });

    it('changes what the page shows once its turn comes, and writes nothing without a change', async () => {
        let current = dashboard;
        arrangeDashboard(() => current, moveWidget('fees', -1), {});
        current = removeWidget('orders')(dashboard);
        await settle();
        expect(put.mock.lastCall![1]).toEqual({
            widgets: [{ name: 'fees' }, { name: 'revenue' }],
            hidden: ['writers', 'orders'],
        });
        put.mockClear();
        arrangeDashboard(() => dashboard, moveWidget('revenue', -1), {});
        await settle();
        expect(put).not.toHaveBeenCalled();
    });

    it('asks for the data of every hidden widget as it resets', async () => {
        resetDashboard(() => dashboard, {});
        await settle();
        expect(destroy.mock.lastCall![0]).toBe('/admin/layout');
        expect(destroy.mock.lastCall![1]!.only).toEqual(['dashboard', 'widget:writers']);
    });
});

describe('the widths of a widget', () => {
    const t = wordsOf({
        'widgets.layout.half': 'Half',
        'widgets.layout.full': 'Full width',
        'widgets.layout.share': ':span of :total',
    });
    const choices = (columns: Dashboard['columns'], span: Widget['columnSpan'], width: number) => {
        const { choices, value } = widthChoices(columns, widget('orders', { columnSpan: span }), width, t);
        return [choices.map(({ label }) => label), value];
    };

    it('are the shares of the grid as wide as it is', () => {
        expect(choices({ default: 1, lg: 2 }, undefined, 31)).toEqual([[], 'full']);
        expect(choices({ default: 1, lg: 2 }, undefined, 32)).toEqual([['Half', 'Full width'], '1']);
        expect(choices({ default: 1, lg: 2 }, { default: 2 }, 60)).toEqual([['Half', 'Full width'], 'full']);
        expect(choices({ default: 3 }, { default: 1, '2xl': 2 }, 42)).toEqual([
            ['1 of 3', '2 of 3', 'Full width'],
            '2',
        ]);
        expect(choices({ default: 3 }, { default: 'full' }, 0)).toEqual([['1 of 3', '2 of 3', 'Full width'], 'full']);
    });
});

it('names a widget without a heading by its name', () => {
    expect(widgetLabel(widget('posts-overview'))).toBe('Posts overview');
    expect(widgetLabel(widget('fees', { heading: 'Writer fees' }))).toBe('Writer fees');
});
