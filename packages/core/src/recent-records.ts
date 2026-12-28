import type { Resource, ResourceRecord } from './contract.gen';
import { recordKey, recordTitle } from './record';
import { readJson, storageOwnerKey, writeJson, type StorageOwner } from './user-storage';

// Keeps the record's title, and none of its values.
export type RecentRecord = {
    // The resource's.
    slug: string;
    // The resource's model label, such as "Post".
    label: string;
    key: string;
    title: string;
    // The user opened its edit page, rather than its View page.
    edit: boolean;
    // When the user opened it.
    openedAt: string;
};

type PanelOwner = StorageOwner & { panel?: { path: string } | null };

// Newest first.
type Stored = { owner: string; records: RecentRecord[] };

const STORAGE = 'halogen:recent-records';
const LIMIT = 5;

// The user, their tenant and the panel, as `7@https://example.com/admin/forge:/admin`. `undefined` for a guest.
function recordsOwner(page: PanelOwner) {
    const owner = storageOwnerKey(page);
    return owner !== undefined && page.panel ? `${owner}:${page.panel.path}` : undefined;
}

// None when the last record was opened by another user, or in another tenant or panel, whose URLs differ.
/** @internal */
export function recentRecords(page: PanelOwner): RecentRecord[] {
    const owner = recordsOwner(page);
    const stored = readJson<Stored>(STORAGE);
    return owner !== undefined && stored?.owner === owner && Array.isArray(stored.records) ? stored.records : [];
}

// `path` is the panel's.
/** @internal */
export function recentRecordUrl(path: string, record: RecentRecord) {
    return `${path}/${record.slug}/${encodeURIComponent(record.key)}${record.edit ? '/edit' : ''}`;
}

type RecordPage = {
    component: string;
    props: PanelOwner & { resource?: Resource; record?: ResourceRecord };
};

// For the command palette and the default home, when the page is a record's View or Edit page.
/** @internal */
export function rememberRecord({ component, props }: RecordPage) {
    const { resource, record } = props;
    const edit = component === 'Halogen/Resources/Edit';
    const owner = recordsOwner(props);
    if ((!edit && component !== 'Halogen/Resources/View') || !resource || !record || !owner) return;
    const opened: RecentRecord = {
        slug: resource.slug,
        label: resource.modelLabel,
        key: recordKey(resource, record),
        title: recordTitle(resource, record),
        edit,
        openedAt: new Date().toISOString(),
    };
    const others = recentRecords(props).filter((other) => other.slug !== opened.slug || other.key !== opened.key);
    writeJson(STORAGE, { owner, records: [opened, ...others].slice(0, LIMIT) } satisfies Stored);
}
