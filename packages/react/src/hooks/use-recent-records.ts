import { usePage } from '@inertiajs/react';
import { useEffect } from 'react';
import { recordKey, recordTitle } from '@/lib/record';
import type { Resource, ResourceRecord } from '@/types';

/** A record that the user opened: its resource, its key and its title, and none of its values. */
export type RecentRecord = {
    /** The resource's slug. */
    slug: string;
    /** The resource's model label, such as "Post". */
    label: string;
    key: string;
    title: string;
    /** Whether the user opened its edit page, rather than its View page. */
    edit: boolean;
};

/** The records that the user opened last, newest first, with the user they belong to. */
type Stored = { user: string; records: RecentRecord[] };

const STORAGE = 'halogen:recent-records';
const LIMIT = 5;

function read(): Stored | null {
    try {
        const stored = JSON.parse(window.localStorage.getItem(STORAGE) ?? 'null') as Stored | null;
        return stored && Array.isArray(stored.records) ? stored : null;
    } catch {
        return null;
    }
}

/** The records that `user` opened last, newest first: none when the browser's last user was another. */
export function recentRecords(user: string | undefined): RecentRecord[] {
    const stored = read();
    return stored && user !== undefined && stored.user === user ? stored.records : [];
}

/** Forgets the records that the browser's user opened, as their logout does, so that the next user can't see them. */
export function clearRecentRecords() {
    try {
        window.localStorage.removeItem(STORAGE);
    } catch {
        return;
    }
}

/** The URL of a recent record's page under the panel's `path`. */
export function recentRecordUrl(path: string, record: RecentRecord) {
    return `${path}/${record.slug}/${encodeURIComponent(record.key)}${record.edit ? '/edit' : ''}`;
}

/** Remembers the record of each edit or View page that the user opens, for the command palette. */
export function useRecentRecordTracking() {
    const page = usePage<{ resource?: Resource; record?: ResourceRecord }>();
    const { component, url } = page;
    useEffect(() => {
        const { resource, record, auth } = page.props;
        const edit = component === 'Halogen/Resources/Edit';
        if ((!edit && component !== 'Halogen/Resources/View') || !resource || !record || !auth.user) return;
        const user = String(auth.user.id);
        const opened: RecentRecord = {
            slug: resource.slug,
            label: resource.modelLabel,
            key: recordKey(resource, record),
            title: recordTitle(resource, record),
            edit,
        };
        const others = recentRecords(user).filter((other) => other.slug !== opened.slug || other.key !== opened.key);
        try {
            window.localStorage.setItem(
                STORAGE,
                JSON.stringify({ user, records: [opened, ...others].slice(0, LIMIT) } satisfies Stored),
            );
        } catch {
            return;
        }
        // Once per page that the user opens, with the props it opened with.
    }, [component, url]);
}
