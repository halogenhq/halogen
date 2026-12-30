import { isObject, sameJson } from './json';
import { readJson, writeJson } from './user-storage';
import type { Column, TableDensity, TableLayout } from './contract.gen';

// In pixels.
/** @internal */
export const MIN_COLUMN_WIDTH = 48;
/** @internal */
export const MAX_COLUMN_WIDTH = 960;

// The columns that the schema hides start hidden.
/** @internal */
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

// Storage may be unavailable, as in a private window, or hold anything, such as a column that the resource dropped:
// only well-formed values of the table's columns are read.
/** @internal */
export function readLayout(key: string, columns: Column[], density?: TableDensity): TableLayout {
    const layout = defaultLayout(columns, density);
    const stored = readJson(key);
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

// Without the columns that the viewer left as the table has them: a screen's tables share a key, and one hides a column
// that the next one names.
/** @internal */
export function writeLayout(key: string, columns: Column[], layout: TableLayout) {
    const hidden = new Set(columns.filter((column) => column.toggledHiddenByDefault).map((column) => column.name));
    const chosen = Object.entries(layout.columnVisibility).filter(([name, visible]) => visible === hidden.has(name));
    writeJson(key, { ...layout, columnVisibility: Object.fromEntries(chosen) });
}

// The pinned columns come first.
/** @internal */
export function orderedColumns(layout: TableLayout, names: string[]) {
    const rest = [...layout.columnOrder, ...names.filter((name) => !layout.columnOrder.includes(name))];
    return [...layout.pinned, ...rest.filter((name) => !layout.pinned.includes(name))].filter((name) =>
        names.includes(name),
    );
}

/** @internal */
export function withVisibility(layout: TableLayout, id: string, visible: boolean): TableLayout {
    return { ...layout, columnVisibility: { ...layout.columnVisibility, [id]: visible } };
}

// `undefined` gives the column its own width again.
/** @internal */
export function withWidth(layout: TableLayout, id: string, width: number | undefined): TableLayout {
    const { [id]: _, ...sizing } = layout.columnSizing;
    return { ...layout, columnSizing: width === undefined ? sizing : { ...sizing, [id]: clampWidth(width) } };
}

// A pinned column goes after those pinned before it, and keeps the `width` it renders at, so that the columns that
// scroll under it don't move it.
/** @internal */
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

// `names` are the columns that move. One left out of them, such as a title that the table keeps in place, is never the
// neighbour.
/** @internal */
export function withMoved(layout: TableLayout, names: string[], id: string, offset: -1 | 1): TableLayout {
    if (layout.pinned.includes(id)) return { ...layout, pinned: swapped(layout.pinned, id, offset) };
    const order = [...layout.columnOrder, ...names.filter((name) => !layout.columnOrder.includes(name))];
    const among = (name: string) => names.includes(name) && !layout.pinned.includes(name);
    return { ...layout, columnOrder: swapped(order, id, offset, among) };
}

// A drag gives the whole list's order, in which a pinned column still comes before the rest.
/** @internal */
export function withOrder(layout: TableLayout, order: string[]): TableLayout {
    const isPinned = (name: string) => layout.pinned.includes(name);
    return { ...layout, pinned: order.filter(isPinned), columnOrder: order.filter((name) => !isPinned(name)) };
}

// Whether both show `columns` alike, whatever their records leave out.
/** @internal */
export function sameLayout(a: TableLayout, b: TableLayout, columns: Pick<Column, 'name'>[]): boolean {
    const names = columns.map((column) => column.name);
    const shown = (layout: TableLayout) => [
        layout.density,
        orderedColumns(layout, names),
        layout.pinned.filter((name) => names.includes(name)),
        names.map((name) => layout.columnVisibility[name] !== false),
        names.map((name) => layout.columnSizing[name] ?? null),
    ];
    return sameJson(shown(a), shown(b));
}

// `among` keeps the names that count as neighbours.
function swapped(order: string[], id: string, offset: -1 | 1, among: (name: string) => boolean = () => true) {
    const group = order.filter(among);
    const index = group.indexOf(id);
    const neighbour = index < 0 ? undefined : group[index + offset];
    if (neighbour === undefined) return order;
    return order.map((name) => (name === id ? neighbour : name === neighbour ? id : name));
}

function clampWidth(width: number) {
    return Math.round(Math.min(MAX_COLUMN_WIDTH, Math.max(MIN_COLUMN_WIDTH, width)));
}
