import { linkCacheTags, recordCacheTag, resourceCacheTag } from './cache-tags';
import { isObject } from './json';
import { isSafeUrl } from './url';
import type {
    Breadcrumb,
    CellState,
    RecordAbilities,
    RecordAbility,
    RecordUrls,
    Resource,
    ResourceRecord,
} from './contract.gen';
import type { BreadcrumbItem } from './types';

// The key that the record's URLs and the list page's `can` props use.
export function recordKey(resource: Resource, record: ResourceRecord) {
    return String(record[resource.recordRouteKeyName]);
}

// The route key is one path segment however it reads.
export function recordUrl(base: string, resource: Resource, record: ResourceRecord) {
    return `${base}/${encodeURIComponent(recordKey(resource, record))}`;
}

// A crumb links only where the user may open its page.
export function breadcrumbItems(breadcrumbs: readonly Breadcrumb[] | null | undefined): BreadcrumbItem[] {
    return (breadcrumbs ?? []).map(({ title, url }) => ({ title, href: url ?? undefined }));
}

// The server's `RECORD_TITLE`: what the resource's `record_title` gives the record, beside its attributes.
export const RECORD_TITLE = '$title';

// The resource's `record_title`, or else its `recordTitleAttribute`, or the route key when the resource names none.
export function recordTitle(resource: Resource, record: ResourceRecord) {
    const title = record[RECORD_TITLE];
    if (typeof title === 'string') return title;
    return String(record[resource.recordTitleAttribute ?? resource.recordRouteKeyName] ?? '');
}

// The server's `CELL_STATES`: what the columns' closures, such as `TextColumn::tooltip_with`, give a row's cells, by
// column name.
export const CELL_STATES = '$cells';

export function cellState(record: ResourceRecord, name: string): CellState | undefined {
    const cells = record[CELL_STATES];
    if (!isObject(cells)) return undefined;
    return (cells as Record<string, CellState | undefined>)[name] ?? undefined;
}

// `only` reloads the page's props alone, as a simple resource's row does to open its modal, with no prefetch.
export type RowTarget = { url: string; cacheTags: string[]; only?: string[] };

// A row leads where the table's `record_url` says, or else to the record's edit page, or its View page when the user
// may only view it. An embedded table's rows open their actions instead, and so do the rows of a table whose rows do
// something else on a click.
export function rowTarget({
    resource,
    record,
    base,
    panelPath,
    recordUrls,
    can,
    editInModal,
    embedded = false,
}: {
    resource: Resource;
    record: ResourceRecord;
    base: string;
    panelPath: string;
    recordUrls: RecordUrls;
    can: RecordAbilities;
    editInModal?: { url: (record: ResourceRecord) => string; only: string[] };
    embedded?: boolean;
}): RowTarget | null {
    if (embedded || (resource.table.recordClick ?? 'page') !== 'page') return null;
    const key = recordKey(resource, record);
    if (Object.hasOwn(recordUrls, key)) {
        const url = recordUrls[key];
        return url === null || !isSafeUrl(url) ? null : { url, cacheTags: linkCacheTags(panelPath, url) };
    }
    const allows = (ability: RecordAbility) => can[key]?.includes(ability) ?? false;
    const cacheTags = [resourceCacheTag(resource.slug), recordCacheTag(resource.slug, key)];
    if (editInModal && allows('update')) return { url: editInModal.url(record), cacheTags: [], only: editInModal.only };
    if (allows('update')) return { url: `${recordUrl(base, resource, record)}/edit`, cacheTags };
    if (allows('view')) return { url: recordUrl(base, resource, record), cacheTags };
    return null;
}
