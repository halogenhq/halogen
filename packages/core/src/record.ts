import type { Breadcrumb, CellState, Resource, ResourceRecord } from './contract.gen';
import type { BreadcrumbItem } from './types';

/** The record's route key, which its URLs and the list page's `can` props use. */
export function recordKey(resource: Resource, record: ResourceRecord) {
    return String(record[resource.recordRouteKeyName]);
}

/** The URL of the record under its resource's URL `base`, whose route key is one path segment however it reads. */
export function recordUrl(base: string, resource: Resource, record: ResourceRecord) {
    return `${base}/${encodeURIComponent(recordKey(resource, record))}`;
}

/**
 * The server's breadcrumbs as the layout draws them: a nested resource's parent list and parent record above its own
 * pages, or a record page's, each a link unless the user may not open it.
 */
export function breadcrumbItems(breadcrumbs: readonly Breadcrumb[] | null | undefined): BreadcrumbItem[] {
    return (breadcrumbs ?? []).map(({ title, url }) => ({ title, href: url ?? undefined }));
}

/**
 * The key under which a record carries the title that its resource's `record_title` gives it, beside its attributes:
 * the server's `RECORD_TITLE`.
 */
export const RECORD_TITLE = '$title';

/**
 * The record's title: the one that its resource's `record_title` gives it, or else its `recordTitleAttribute`, or its
 * route key when the resource names none.
 */
export function recordTitle(resource: Resource, record: ResourceRecord) {
    const title = record[RECORD_TITLE];
    if (typeof title === 'string') return title;
    return String(record[resource.recordTitleAttribute ?? resource.recordRouteKeyName] ?? '');
}

/**
 * The key of a list's row under which it carries what its columns' closures, such as `TextColumn::tooltip_with`, give
 * its cells, by column name: the server's `CELL_STATES`.
 */
export const CELL_STATES = '$cells';

/**
 * What the closures of the column `name` give the record's cell: its own tooltip, color, icon or description, or the
 * disabled control of an editable column.
 */
export function cellState(record: ResourceRecord, name: string): CellState | undefined {
    const cells = record[CELL_STATES];
    if (!cells || typeof cells !== 'object' || Array.isArray(cells)) return undefined;
    return (cells as Record<string, CellState | undefined>)[name] ?? undefined;
}
