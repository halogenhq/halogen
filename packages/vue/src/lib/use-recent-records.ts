import {
    readJson,
    writeJson,
    recordKey,
    recordTitle,
    storageOwnerKey,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { usePage } from '@inertiajs/vue3';
import { watch } from 'vue';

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
};

// Newest first. `owner` is the user and the tenant that they belong to (`storageOwnerKey`).
type Stored = { owner: string; records: RecentRecord[] };

const STORAGE = 'halogen:recent-records';
const LIMIT = 5;

// None when the browser's last user was another, or the same user under another tenant, whose records the panel's URLs
// don't reach.
export function recentRecords(owner: string | undefined): RecentRecord[] {
    const stored = readJson<Stored>(STORAGE);
    return owner !== undefined && stored?.owner === owner && Array.isArray(stored.records) ? stored.records : [];
}

// `path` is the panel's.
export function recentRecordUrl(path: string, record: RecentRecord) {
    return `${path}/${record.slug}/${encodeURIComponent(record.key)}${record.edit ? '/edit' : ''}`;
}

// For the command palette.
export function useRecentRecordTracking() {
    const page = usePage<{ resource?: Resource; record?: ResourceRecord }>();
    watch(
        () => [page.component, page.url],
        () => {
            const { component } = page;
            const { resource, record } = page.props;
            const edit = component === 'Halogen/Resources/Edit';
            const owner = storageOwnerKey(page.props);
            if ((!edit && component !== 'Halogen/Resources/View') || !resource || !record || !owner) return;
            const opened: RecentRecord = {
                slug: resource.slug,
                label: resource.modelLabel,
                key: recordKey(resource, record),
                title: recordTitle(resource, record),
                edit,
            };
            const others = recentRecords(owner).filter(
                (other) => other.slug !== opened.slug || other.key !== opened.key,
            );
            writeJson(STORAGE, { owner, records: [opened, ...others].slice(0, LIMIT) } satisfies Stored);
        },
        { flush: 'post', immediate: !import.meta.env.SSR },
    );
}
