import { expect, it } from 'vitest';
import type { Widget } from './contract.gen';
import { managerProp, showsTable, widgetProp } from './page-props';

it('names the props of a relation manager and a widget, and tells the widgets that draw rows', () => {
    expect(managerProp('comments')).toBe('relationManager:comments');
    expect(widgetProp('latest')).toBe('widget:latest');
    const shows = (component: string) => showsTable({ component } as Widget);
    expect([shows('TableWidget'), shows('CalendarWidget'), shows('Chart')]).toEqual([true, true, false]);
});
