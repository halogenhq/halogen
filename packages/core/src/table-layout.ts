import type { Column, TableDensity } from './schema.gen';

/**
 * How a viewer lays a table out: which columns show, in which order, which stay pinned at the start while the rest
 * scrolls, how wide the columns they resized are, in pixels, and how dense the rows are. The browser keeps it per panel
 * and resource, and it names the schema's columns only.
 */
export type TableLayout = {
    columnVisibility: Record<string, boolean>;
    columnOrder: string[];
    pinned: string[];
    columnSizing: Record<string, number>;
    density: TableDensity;
};

/** The narrowest and widest a viewer may make a column, in pixels. */
export const MIN_COLUMN_WIDTH = 48;
export const MAX_COLUMN_WIDTH = 960;

/**
 * The layout of a table that the viewer hasn't changed: the columns the schema hides start hidden, and the rows have
 * the table's `density`.
 */
export function defaultLayout(columns: Column[], density: TableDensity = 'compact'): TableLayout {
    return {
        columnVisibility: Object.fromEntries(
            columns.filter((column) => column.toggledHiddenByDefault).map((column) => [column.name, false]),
        ),
        columnOrder: [],
        pinned: [],
        columnSizing: {},
        density,
    };
}

/**
 * The layout that the browser keeps under `key`, over the default one. Storage may be unavailable, as in a private
 * window, or hold anything, such as a column the resource no longer has: only well-formed values of the table's
 * columns are read, and everything else is dropped.
 */
export function readLayout(key: string, columns: Column[], density?: TableDensity): TableLayout {
    const layout = defaultLayout(columns, density);
    let stored: unknown;
    try {
        stored = JSON.parse(localStorage.getItem(key) ?? 'null');
    } catch {
        return layout;
    }
    if (!isObject(stored)) return layout;
    const names = new Set(columns.map((column) => column.name));
    const known = (value: unknown): value is string => typeof value === 'string' && names.has(value);
    if (isObject(stored.columnVisibility)) {
        for (const column of columns) {
            const visible = stored.columnVisibility[column.name];
            if (column.toggleable && typeof visible === 'boolean') layout.columnVisibility[column.name] = visible;
        }
    }
    if (Array.isArray(stored.columnOrder)) layout.columnOrder = [...new Set(stored.columnOrder.filter(known))];
    if (Array.isArray(stored.pinned)) layout.pinned = [...new Set(stored.pinned.filter(known))];
    if (isObject(stored.columnSizing)) {
        for (const [name, width] of Object.entries(stored.columnSizing)) {
            if (known(name) && typeof width === 'number' && Number.isFinite(width))
                layout.columnSizing[name] = clampWidth(width);
        }
    }
    if (stored.density === 'comfortable' || stored.density === 'compact') layout.density = stored.density;
    return layout;
}

export function writeLayout(key: string, layout: TableLayout) {
    try {
        localStorage.setItem(key, JSON.stringify(layout));
    } catch {
        // The layout then lasts until the page is left.
    }
}

/** The table's columns, by name, in the order `layout` shows them: the pinned ones first, then the rest in its order. */
export function orderedColumns(layout: TableLayout, names: string[]) {
    const rest = [...layout.columnOrder, ...names.filter((name) => !layout.columnOrder.includes(name))];
    return [...layout.pinned, ...rest.filter((name) => !layout.pinned.includes(name))].filter((name) =>
        names.includes(name),
    );
}

/** `layout` with the column `id` shown or hidden. */
export function withVisibility(layout: TableLayout, id: string, visible: boolean): TableLayout {
    return { ...layout, columnVisibility: { ...layout.columnVisibility, [id]: visible } };
}

/** `layout` with the column `id` at `width` pixels, or at its own width again. */
export function withWidth(layout: TableLayout, id: string, width: number | undefined): TableLayout {
    const { [id]: _, ...sizing } = layout.columnSizing;
    return { ...layout, columnSizing: width === undefined ? sizing : { ...sizing, [id]: clampWidth(width) } };
}

/**
 * `layout` with the column `id` pinned at the start, after the columns pinned before it, or no longer pinned. A column
 * keeps the `width` it renders at once pinned, so that the columns that scroll under it don't move it.
 */
export function withPinned(layout: TableLayout, id: string, pinned: boolean, width?: number): TableLayout {
    const others = layout.pinned.filter((other) => other !== id);
    const kept = layout.columnSizing[id] ?? width;
    return {
        ...layout,
        pinned: pinned ? [...others, id] : others,
        columnSizing:
            pinned && kept !== undefined ? { ...layout.columnSizing, [id]: clampWidth(kept) } : layout.columnSizing,
    };
}

/** `layout` with the column `id` swapped with its neighbour `offset` away: among the pinned ones, or among the rest. */
export function withMoved(layout: TableLayout, names: string[], id: string, offset: -1 | 1): TableLayout {
    if (layout.pinned.includes(id)) return { ...layout, pinned: swapped(layout.pinned, id, offset) };
    const order = [...layout.columnOrder, ...names.filter((name) => !layout.columnOrder.includes(name))];
    return { ...layout, columnOrder: swapped(order, id, offset, (name) => !layout.pinned.includes(name)) };
}

/** `order` with `id` swapped with its neighbour `offset` away among the names that `among` keeps. */
function swapped(order: string[], id: string, offset: -1 | 1, among: (name: string) => boolean = () => true) {
    const group = order.filter(among);
    const index = group.indexOf(id);
    const neighbour = index < 0 ? undefined : group[index + offset];
    if (neighbour === undefined) return order;
    return order.map((name) => (name === id ? neighbour : name === neighbour ? id : name));
}

function isObject(value: unknown): value is Record<string, unknown> {
    return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/** `width`, in pixels, within the widths a viewer may give a column. */
export function clampWidth(width: number) {
    return Math.round(Math.min(MAX_COLUMN_WIDTH, Math.max(MIN_COLUMN_WIDTH, width)));
}
