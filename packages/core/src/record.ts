import type { PageProps } from '@inertiajs/core';
import { linkCacheTags, recordCacheTag, resourceCacheTag } from './cache-tags';
import type { EntryComponent } from './components';
import { isObject } from './json';
import { withList } from './record-navigation';
import { isSafeUrl } from './url';
import type {
    Breadcrumb,
    CellState,
    CustomEntry,
    NumberFormat,
    RecordAbilities,
    RecordAbility,
    RecordUrls,
    Resource,
    ResourceRecord,
} from './contract.gen';
import type { BreadcrumbItem } from './types';

// The key that the record's URLs and the list page's `can` props use.
export function recordKey(resource: Pick<Resource, 'recordRouteKeyName'>, record: ResourceRecord) {
    return String(record[resource.recordRouteKeyName]);
}

// What a list asks for goes under its own address, which a lens's page has another of, while its records stay under
// the resource's.
/** @internal */
export function listUrl(panelPath: string, resource: Resource) {
    const url = `${panelPath}/${resource.slug}`;
    return resource.lens ? `${url}/lenses/${resource.lens}` : url;
}

// The route key is one path segment however it reads.
/** @internal */
export function recordUrl(base: string, resource: Pick<Resource, 'recordRouteKeyName'>, record: ResourceRecord) {
    return `${base}/${encodeURIComponent(recordKey(resource, record))}`;
}

// A crumb links only where the user may open its page.
/** @internal */
export function breadcrumbItems(breadcrumbs: readonly Breadcrumb[] | null | undefined): BreadcrumbItem[] {
    return (breadcrumbs ?? []).map(({ title, url }) => ({ title, href: url ?? undefined }));
}

// The record's own `$title`, or else its `recordTitleAttribute`, or the route key when the resource names none or the
// record comes without it, as a form that keeps the title's field from its user sends it.
export function recordTitle(
    resource: Pick<Resource, 'recordRouteKeyName' | 'recordTitleAttribute'>,
    record: ResourceRecord,
) {
    const attribute = resource.recordTitleAttribute;
    const isNamed = attribute != null && record[attribute] !== undefined;
    return record.$title ?? String(record[isNamed ? attribute : resource.recordRouteKeyName] ?? '');
}

// What the columns' closures, such as a tooltip's, give the row's cell of the column `name`.
export function cellState(record: ResourceRecord, name: string): CellState | undefined {
    return record.$cells?.[name];
}

// What an entry of a form shows: the HTML that the server rendered for it beside a field of its name, or else the record's
// value.
/** @internal */
export function entryValue(record: ResourceRecord | undefined, entry: EntryComponent | CustomEntry): unknown {
    const html = 'html' in entry && entry.html && record?.$html?.[entry.name];
    return typeof html === 'string' ? html : record?.[entry.name];
}

// The ISO 4217 code of the currency of the record's own amount, which an infolist's entry states carry for the entry
// `name`.
/** @internal */
export function ownCurrency(values: Readonly<Record<string, unknown>> | undefined, name: string): string | undefined {
    const currencies = values?.$currencies;
    const currency = isObject(currencies) ? currencies[name] : undefined;
    return typeof currency === 'string' ? currency : undefined;
}

// A text column or entry whose amount shows in `currency`, or as declared where the record names none.
/** @internal */
export function inCurrency<T extends { numeric?: NumberFormat }>(format: T, currency: string | undefined): T {
    return currency ? { ...format, numeric: { ...format.numeric, currency } } : format;
}

// The URL that answers the peek of the entry `name`, which an infolist's entry states carry.
/** @internal */
export function peekUrl(values: Readonly<Record<string, unknown>>, name: string): string | undefined {
    const peeks = values.$peeks;
    const url = isObject(peeks) ? peeks[name] : undefined;
    return typeof url === 'string' ? url : undefined;
}

// `only` reloads the page's props alone, as a simple resource's row does to open its modal, with no prefetch.
export type RowTarget = { url: string; cacheTags: string[]; only?: string[] };

// What the rows of a table that another page embeds open: a widget's their record's page, and a relation manager's their
// Edit or View action, since a record there has no page.
export type EmbeddedRows = 'page' | 'action';

// A row leads where the table's record URL says, or else to the record's edit page, or its View page when the user
// may only view it, which carries `list`. The rows of a table whose rows do something else on a click lead nowhere, but
// in a widget, which has no selection, expansion or preview.
export function rowTarget({
    resource,
    record,
    base,
    panelPath,
    recordUrls,
    can,
    list,
    editInModal,
    embedded,
}: {
    resource: Resource;
    record: ResourceRecord;
    base: string;
    panelPath: string;
    recordUrls: RecordUrls;
    can: RecordAbilities;
    list?: string;
    editInModal?: { url: (record: ResourceRecord) => string; only: string[] };
    embedded?: EmbeddedRows;
}): RowTarget | null {
    if (embedded !== 'page' && (resource.table.recordClick ?? 'page') !== 'page') return null;
    const key = recordKey(resource, record);
    const page = recordUrl(base, resource, record);
    if (Object.hasOwn(recordUrls, key)) {
        const url = recordUrls[key];
        if (url === null || !isSafeUrl(url)) return null;
        return { url: withList(url, page, list), cacheTags: linkCacheTags(panelPath, url) };
    }
    if (embedded === 'action') return null;
    const allows = (ability: RecordAbility) => can[key]?.includes(ability) ?? false;
    const cacheTags = [resourceCacheTag(resource.slug), recordCacheTag(resource.slug, key)];
    if (editInModal && allows('update')) return { url: editInModal.url(record), cacheTags: [], only: editInModal.only };
    if (allows('update')) return { url: withList(`${page}/edit`, page, list), cacheTags };
    if (allows('view')) return { url: withList(page, page, list), cacheTags };
    return null;
}

// What an instant visit to the Create page draws from, before the server answers. The header and the form's actions stay
// empty until it says what they are.
/** @internal */
export function createPageProps(props: PageProps, shared: Partial<PageProps>) {
    return { ...shared, resource: props.resource, formActions: {}, headerActions: [], actionStates: {} };
}
