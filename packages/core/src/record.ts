import type { CellState, Resource, ResourceRecord } from './schema.gen';

/** The record's route key, which its URLs and the list page's `can` props use. */
export function recordKey(resource: Resource, record: ResourceRecord) {
    return String(record[resource.recordRouteKeyName]);
}

/** The URL of the record under its resource's URL `base`, whose route key is one path segment however it reads. */
export function recordUrl(base: string, resource: Resource, record: ResourceRecord) {
    return `${base}/${encodeURIComponent(recordKey(resource, record))}`;
}

/** The record's `recordTitleAttribute`, or its route key when the resource names none. */
export function recordTitle(resource: Resource, record: ResourceRecord) {
    return String(record[resource.recordTitleAttribute ?? resource.recordRouteKeyName] ?? '');
}

/**
 * The key of a list's row under which it carries what its columns' closures, such as `TextColumn::tooltip_using`, give
 * its cells, by column name: the server's `CELL_STATES`.
 */
export const CELL_STATES = '$cells';

/** What the closures of the column `name` give the record's cell: its own tooltip, color, icon or description. */
export function cellState(record: ResourceRecord, name: string): CellState | undefined {
    const cells = record[CELL_STATES];
    if (!cells || typeof cells !== 'object' || Array.isArray(cells)) return undefined;
    return (cells as Record<string, CellState | undefined>)[name] ?? undefined;
}
