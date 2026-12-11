// A live record form (S-CA-01, S-CA-05, S-CA-06, D55): the edit page's `record` prop is live on the record's channel,
// and each save that another browser makes reloads it alone, so that the user's projection and policy still run on
// the server, and the form merges it field by field.
import type { FormStore, FormStoreValues, PresenceMember, ResourceRecord } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import type { Presence } from '@/hooks/use-field-focus';
import { RECORDS_CHANGED, type RecordsChanged } from '@halogenhq/core';
import { useIsRequesting } from '@/lib/writes';

/** The last write that another user made of the record, as the form tells the user of it. */
export type RecordChange = {
    /** Who wrote it, when they are on the record's presence channel. */
    by?: PresenceMember;
    /** Whether they deleted the record. */
    deleted: boolean;
};

/**
 * Follows the saves that other browsers make of the record that `store` edits, of the resource `resource`. The form
 * holds back the reload that Inertia would make, and reloads the record itself once no request of the page's is in
 * flight, from the values it has as the reload begins: `mergeRecord` takes their changes into the fields the user left
 * alone and lists the conflicts, and the text typed while the reload runs stays. A deleted record isn't reloaded, nor
 * is any other prop of its page from then on, and the change that deleted it stays the last. It returns the last change, with its writer among `presence`'s members.
 */
export function useLiveRecord(store: FormStore, resource: string, presence: Presence): RecordChange | null {
    const [change, setChange] = useState<RecordChange | null>(null);
    const [stale, setStale] = useState(false);
    const requesting = useIsRequesting();
    const latest = useRef(store);
    const members = useRef(presence);
    const gone = useRef(false);
    useEffect(() => {
        latest.current = store;
        members.current = presence;
    });
    const merges = !!store.mergeRecord;

    useEffect(() => {
        if (!merges) return;
        return router.on('live', ({ detail }) => {
            if (detail.event !== RECORDS_CHANGED || !detail.props.includes('record')) return;
            const written = detail.payload as Partial<RecordsChanged>;
            if (written.resource !== resource) return;
            // The delete stands for the rest of the page, past what comes after it, such as the run of the action
            // that deleted the record, which tells the record's channel too.
            if (gone.current) return false;
            setChange({ by: members.current.member(written.actor), deleted: written.deleted === true });
            if (written.deleted) gone.current = true;
            else setStale(true);
            return false;
        });
    }, [merges, resource]);

    // Once the record is gone, so is its page: a reload of any of the page's props, such as the navigation's badges,
    // which the same delete makes live, or a poll, would answer 404 and take the form's place with the error page.
    useEffect(() => {
        if (!merges) return;
        return router.on('before', ({ detail: { visit } }) => {
            const partial = visit.only.length > 0 || visit.except.length > 0;
            if (gone.current && partial && visit.url.pathname === window.location.pathname) return false;
        });
    }, [merges]);

    useEffect(() => {
        if (!stale || requesting || store.processing) return;
        setStale(false);
        let snapshot: FormStoreValues = {};
        router.reload({
            only: ['record'],
            onStart: () => {
                snapshot = latest.current.values;
            },
            onSuccess: (page) => {
                const record = (page.props as { record?: ResourceRecord }).record;
                if (record) latest.current.mergeRecord?.(record, snapshot);
            },
        });
    }, [stale, requesting, store.processing]);

    return change;
}
