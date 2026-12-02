import type { Resource, ResourceRecord } from '@/types';

/** The record's route key, which its URLs and the list page's `can` props use. */
export function recordKey(resource: Resource, record: ResourceRecord) {
    return String(record[resource.recordRouteKeyName]);
}

/** The record's `recordTitleAttribute`, or its route key when the resource names none. */
export function recordTitle(resource: Resource, record: ResourceRecord) {
    return String(record[resource.recordTitleAttribute ?? resource.recordRouteKeyName] ?? '');
}
