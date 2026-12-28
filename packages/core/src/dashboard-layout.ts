/** @module @internal */

import { router, type VisitOptions } from '@inertiajs/core';
import type { ColumnSpan, Dashboard, DashboardLayoutWrite, ResponsiveCount, Widget } from './contract.gen';
import { fillingSpans, spanAt, type PerSize } from './grid';
import type { Translator } from './i18n';
import { afterVisits } from './writes';

export { glide } from './glide';

// The address of the dashboard that the user customizes, which the header's buttons share with the grid.
let customized: string | undefined;
const listeners = new Set<() => void>();

export function subscribeToCustomizing(listener: () => void): () => void {
    listeners.add(listener);
    return () => void listeners.delete(listener);
}

export const customizedDashboard = () => customized;

export function customizeDashboard(url: string | undefined): void {
    customized = url;
    listeners.forEach((listener) => listener());
}

// What a menu and a screen reader call a widget, which may have no heading.
export function widgetLabel({ heading, name }: Widget): string {
    if (heading) return heading;
    const words = name.replace(/[-_]+/g, ' ');
    return words.charAt(0).toUpperCase() + words.slice(1);
}

export type LayoutChange = (dashboard: Dashboard) => Dashboard;

function arranged(dashboard: Dashboard, widgets: Widget[], hidden = dashboard.layout!.hidden): Dashboard {
    return { ...dashboard, widgets, layout: { ...dashboard.layout!, hidden, customized: true } };
}

// A widget that `names` leaves out goes after the ones it names.
export function orderWidgets(names: string[]): LayoutChange {
    const place = new Map(names.map((name, index) => [name, index]));
    const at = ({ name }: Widget) => place.get(name) ?? names.length;
    return (dashboard) =>
        arranged(
            dashboard,
            [...dashboard.widgets].sort((a, b) => at(a) - at(b)),
        );
}

export function moveWidget(name: string, by: 1 | -1): LayoutChange {
    return (dashboard) => {
        const names = dashboard.widgets.map((widget) => widget.name);
        const from = names.indexOf(name);
        const to = from + by;
        if (from < 0 || to < 0 || to >= names.length) return dashboard;
        names.splice(from, 1);
        names.splice(to, 0, name);
        return orderWidgets(names)(dashboard);
    };
}

export function removeWidget(name: string): LayoutChange {
    return (dashboard) => {
        const widget = dashboard.widgets.find((one) => one.name === name);
        if (!widget) return dashboard;
        return arranged(
            dashboard,
            dashboard.widgets.filter((one) => one !== widget),
            [...dashboard.layout!.hidden, widget],
        );
    };
}

export function addWidget(name: string): LayoutChange {
    return (dashboard) => {
        const { hidden } = dashboard.layout!;
        const widget = hidden.find((one) => one.name === name);
        if (!widget) return dashboard;
        return arranged(
            dashboard,
            [...dashboard.widgets, widget],
            hidden.filter((one) => one !== widget),
        );
    };
}

export function resizeWidget(name: string, columnSpan: ColumnSpan): LayoutChange {
    return (dashboard) =>
        arranged(
            dashboard,
            dashboard.widgets.map((widget) =>
                widget.name === name ? { ...widget, columnSpan: { default: columnSpan } } : widget,
            ),
        );
}

// The server keeps the width of a widget that the write gives none, so that one which the application declares stays
// the application's.
export function layoutWrite(before: Dashboard, after: Dashboard) {
    const widths = new Map(before.widgets.map(({ name, columnSpan }) => [name, columnSpan]));
    return {
        widgets: after.widgets.map(({ name, columnSpan }) => {
            const width = columnSpan?.default;
            const isResized = widths.has(name) && widths.get(name) !== columnSpan;
            return isResized && width !== undefined ? { name, columnSpan: width } : { name };
        }),
        hidden: after.layout!.hidden.map(({ name }) => name),
    } satisfies DashboardLayoutWrite;
}

type Refusal = Pick<VisitOptions, 'onError' | 'onHttpException'>;

const dataOf = (widgets: Widget[]) => widgets.map(({ name }) => `widget:${name}`);

// Shows the change before the server answers, and asks for the data of the widgets that it adds alone. `current` is the
// dashboard as the page shows it once its turn comes, after the write in flight.
export function arrangeDashboard(current: () => Dashboard, change: LayoutChange, refusal: Refusal): void {
    void afterVisits().then(() => {
        const before = current();
        const after = change(before);
        if (after === before) return;
        const added = after.widgets.filter(({ name }) => !before.widgets.some((widget) => widget.name === name));
        router.put(before.layout!.url, layoutWrite(before, after), {
            only: ['dashboard', ...dataOf(added)],
            preserveScroll: true,
            preserveState: true,
            optimistic: () => ({ dashboard: after }),
            ...refusal,
        });
    });
}

// Any of the widgets that the user hid may come back.
export function resetDashboard(current: () => Dashboard, refusal: Refusal): void {
    void afterVisits().then(() => {
        const { url, hidden } = current().layout!;
        router.delete(url, {
            only: ['dashboard', ...dataOf(hidden)],
            preserveScroll: true,
            preserveState: true,
            ...refusal,
        });
    });
}

type WidthChoice = { value: string; span: ColumnSpan; label: string };

// The widths that a widget may take in a grid of `width` rem, and the one that it has there. A grid of one column has
// none to choose from.
export function widthChoices(
    columns: ResponsiveCount,
    widget: Widget,
    width: number,
    t: Translator,
): { choices: WidthChoice[]; value: string } {
    const { count, span } = spanAt(columns, widget.columnSpan, width);
    if (count === 1) return { choices: [], value: 'full' };
    const choices = Array.from({ length: count - 1 }, (_, index): WidthChoice => {
        const label =
            count === 2 ? t('widgets.layout.half') : t('widgets.layout.share', { span: index + 1, total: count });
        return { value: String(index + 1), span: index + 1, label };
    });
    return {
        choices: [...choices, { value: 'full', span: 'full', label: t('widgets.layout.full') }],
        value: String(span),
    };
}

// How wide each widget is while the user customizes them, as the page draws them. The widths follow the saved order, since
// a row that its last widget fills would otherwise move the others under a pointer that drags one.
export function customizedSpans(tracks: PerSize<number>, widgets: Widget[]) {
    return fillingSpans(
        tracks,
        widgets.map((widget) => ({ ...widget, visibleFrom: undefined })),
        1,
    );
}

// The width of the grid around a widget's menu, in rem.
export function gridWidth(trigger: Element | null): number {
    const rem = Number.parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
    return (trigger?.closest('[data-slot=grid]')?.clientWidth ?? 0) / rem;
}

// What takes the focus once a widget leaves with its menu: the next widget's menu, or the one before it, or else the
// button that ends the customizing. The renderers mark them `data-widget-menu` and `data-customize-dashboard`.
export function menuBeside(trigger: Element | null): HTMLElement | null {
    const menus = [...document.querySelectorAll<HTMLElement>('[data-widget-menu]')];
    const index = menus.findIndex((menu) => menu === trigger);
    return menus[index + 1] ?? menus[index - 1] ?? document.querySelector<HTMLElement>('[data-customize-dashboard]');
}

// Shows a widget that the user added, which goes last.
export function showLastWidget(root: Element | null): void {
    root?.querySelector('[data-slot=grid]')?.lastElementChild?.scrollIntoView({ block: 'nearest' });
}
