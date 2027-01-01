import { expect, it } from 'vitest';
import type { Widget } from './contract.gen';
import { managerProp, showsTable, widgetNames, widgetProp } from './page-props';

it('names the props of a relation manager and a widget, and tells the widgets that draw rows', () => {
    expect(managerProp('comments')).toBe('relationManager:comments');
    expect(widgetProp('latest')).toBe('widget:latest');
    const shows = (component: string) => showsTable({ component } as Widget);
    expect([shows('TableWidget'), shows('CalendarWidget'), shows('PlannerWidget')]).toEqual([true, true, true]);
    expect(shows('ChartWidget')).toBe(false);
});

it('names widgets by their headings and figures, and not at all while one has no name', () => {
    const growth = { name: 'growth', component: 'ChartWidget', heading: 'Growth' };
    const signUps = { name: 'sign-ups', component: 'StatsOverviewWidget' };
    const figures = (...labels: string[]) => ({ 'widget:sign-ups': { stats: labels.map((label) => ({ label })) } });
    const names = (widgets: Widget[], props: object = {}) => widgetNames(widgets, props);

    expect(names([growth, signUps], figures('Sign-ups', 'Churn'))).toEqual(['Growth', 'Sign-ups', 'Churn']);
    expect(names([growth, { ...signUps, heading: 'This month' }])).toEqual(['Growth', 'This month']);
    expect(names([growth, signUps], figures()), 'an overview without figures draws nothing').toEqual(['Growth']);
    expect(names([growth, signUps]), 'its figures are on their way').toEqual([]);
    expect(names([growth, { name: 'weather', component: 'Weather' }])).toEqual([]);
});
