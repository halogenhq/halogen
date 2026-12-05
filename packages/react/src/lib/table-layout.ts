import type { Column } from '@/types';

export type Density = 'compact' | 'comfortable';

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
    density: Density;
};

/** The narrowest and widest a viewer may make a column, in pixels. */
export const MIN_COLUMN_WIDTH = 48;
export const MAX_COLUMN_WIDTH = 960;

/** The layout of a table that the viewer hasn't changed: the columns the schema hides start hidden. */
export function defaultLayout(columns: Column[]): TableLayout {
    return {
        columnVisibility: Object.fromEntries(
            columns.filter((column) => column.toggledHiddenByDefault).map((column) => [column.name, false]),
        ),
        columnOrder: [],
        pinned: [],
        columnSizing: {},
        density: 'compact',
    };
}

/**
 * The layout that the browser keeps under `key`, over the default one. Storage may be unavailable, as in a private
 * window, or hold anything, such as a column the resource no longer has: only well-formed values of the table's
 * columns are read, and everything else is dropped.
 */
export function readLayout(key: string, columns: Column[]): TableLayout {
    const layout = defaultLayout(columns);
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

function isObject(value: unknown): value is Record<string, unknown> {
    return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/** `width`, in pixels, within the widths a viewer may give a column. */
export function clampWidth(width: number) {
    return Math.round(Math.min(MAX_COLUMN_WIDTH, Math.max(MIN_COLUMN_WIDTH, width)));
}
