import type { StatsOverview, Widget } from './contract.gen';

// The page prop that holds the relation's table.
/** @internal */
export function managerProp(name: string): `relationManager:${string}` {
    return `relationManager:${name}`;
}

// The page prop that holds the widget's data.
/** @internal */
export function widgetProp(name: string): `widget:${string}` {
    return `widget:${name}`;
}

// What names the widgets together: each one's heading, or the labels of an overview's figures where it has none. Empty
// while one of them has no name, as an overview whose figures haven't loaded, so that the names never leave one out.
/** @internal */
export function widgetNames(widgets: Widget[], props: object): string[] {
    const names = widgets.map(({ name, component, heading }) => {
        if (heading) return [heading];
        if (component !== 'StatsOverviewWidget') return null;
        const data = (props as Record<string, unknown>)[widgetProp(name)] as StatsOverview | undefined;
        return data ? data.stats.map(({ label }) => label) : null;
    });
    return names.includes(null) ? [] : names.flatMap((own) => own ?? []);
}

/** @internal */
export const showsTable = ({ component }: Widget) =>
    component === 'TableWidget' || component === 'CalendarWidget' || component === 'PlannerWidget';
