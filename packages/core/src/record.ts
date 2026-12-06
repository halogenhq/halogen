import type { Resource } from './schema.gen';
import type { ResourceRecord } from './types';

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
