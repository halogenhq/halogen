import type { Breadcrumb, CellState, PageHeading, Resource, ResourceRecord } from './schema.gen';
import type { BreadcrumbItem, LayoutProps } from './types';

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

/** The page prop of a simple resource's list that its create or edit modal starts from, which a partial reload asks for. */
export const RECORD_MODAL = 'recordModal';

/** The query string's key that opens a simple resource's create modal on its list, as `?create=1`. */
const CREATE = 'create';

/** The query string's key that opens a simple resource's edit modal on the record with its route key, as `?edit=12`. */
const EDIT = 'edit';

/** How a visit opens a simple resource's modal: a partial reload of its prop alone, which keeps the list as it is. */
export const RECORD_MODAL_VISIT = { only: [RECORD_MODAL], preserveState: true, preserveScroll: true };

/**
 * The URL of the simple resource's list at `url`, a path or an absolute URL, that opens its modal on the record whose
 * route key is `key`, or else on a new record, keeping the list's query.
 */
export function recordModalUrl(url: string, key?: string) {
    return withQuery(url, (params) => {
        params.delete(CREATE);
        params.delete(EDIT);
        if (key === undefined) params.set(CREATE, '1');
        else params.set(EDIT, key);
    });
}

/** The URL of the simple resource's list at `url` without its modal. */
export function withoutRecordModal(url: string) {
    return withQuery(url, (params) => {
        params.delete(CREATE);
        params.delete(EDIT);
    });
}

/** What the URL of a simple resource's list opens its modal on: the record's route key, `null` for a new record, or `undefined` for none. */
export function openedRecordModal(url: string): string | null | undefined {
    const params = new URL(url, 'http://localhost').searchParams;
    if (params.has(EDIT)) return params.get(EDIT);
    return params.has(CREATE) ? null : undefined;
}

/** `url` with its query string changed by `change`, as a path when it is one. */
function withQuery(url: string, change: (params: URLSearchParams) => void) {
    const target = new URL(url, 'http://localhost');
    change(target.searchParams);
    const path = `${target.pathname}${target.search}${target.hash}`;
    return /^[a-z][a-z\d+.-]*:/i.test(url) ? `${target.origin}${path}` : path;
}

/**
 * The layout of a resource's page as the resource's `page_heading` changes it: each of the title, the heading, the
 * line under it and the last breadcrumb that the heading sets. A page without breadcrumbs gets the one it names.
 */
export function withHeading<Node>(
    layout: LayoutProps<Node>,
    heading: PageHeading | null | undefined,
): LayoutProps<Node> {
    if (!heading) return layout;
    const { title, heading: text, subheading, breadcrumb } = heading;
    const breadcrumbs = layout.breadcrumbs?.length ? layout.breadcrumbs : undefined;
    return {
        ...layout,
        title: title ?? layout.title,
        heading: text ?? layout.heading,
        description: subheading ?? layout.description,
        breadcrumbs: !breadcrumb
            ? layout.breadcrumbs
            : breadcrumbs
              ? [...breadcrumbs.slice(0, -1), { title: breadcrumb }]
              : [{ title: breadcrumb }],
    };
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
