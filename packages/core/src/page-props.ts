import type { Widget } from './contract.gen';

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

/** @internal */
export const showsTable = ({ component }: Widget) =>
    component === 'TableWidget' || component === 'CalendarWidget' || component === 'PlannerWidget';
