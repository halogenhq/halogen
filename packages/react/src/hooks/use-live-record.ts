// A live record form (S-CA-01, S-CA-05, S-CA-06, D55): the edit page's `record` prop is live on the record's channel,
// and each save that another browser makes reloads it alone, so that the user's projection and policy still run on
// the server, and the form merges it field by field.
import {
    RECORDS_CHANGED,
    yieldToWrites,
    type FormStore,
    type FormValues,
    type PresenceMember,
    type RecordsChanged,
    type ResourceRecord,
} from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import type { Presence } from '@/hooks/use-field-focus';
import { useFormSelector } from '@/hooks/use-form-store';
import { useIsWriting } from '@/lib/writes';

// The last write that another user made of the record.
export type RecordChange = {
    // When the writer is on the record's presence channel.
    by?: PresenceMember;
    deleted: boolean;
};

// The form holds back the reload that Inertia would make, and reloads the record itself once no write is in flight, from
// the values it has as the reload begins, so that the text typed while it runs stays. A write that overtakes the reload
// may save over the version it read, so the reload starts again after it. A deleted record isn't reloaded, nor is any
// other prop of its page from then on.
export function useLiveRecord(store: FormStore, resource: string, presence: Presence): RecordChange | null {
    const [change, setChange] = useState<RecordChange | null>(null);
    const [stale, setStale] = useState(false);
    const writing = useIsWriting();
    const members = useRef(presence);
    const gone = useRef(false);
    useEffect(() => {
        members.current = presence;
    });
    const merges = useFormSelector(store, (form) => form.isEditing);
    const processing = useFormSelector(store, (form) => form.processing);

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
        if (!stale || writing || processing) return;
        setStale(false);
        let snapshot: FormValues = {};
        router.reload(
            yieldToWrites({
                only: ['record'],
                onStart: () => {
                    snapshot = store.getSnapshot().values;
                },
                onSuccess: (page) => {
                    const record = (page.props as { record?: ResourceRecord }).record;
                    if (record) store.mergeRecord(record, snapshot);
                },
                onCancel: () => setStale(true),
            }),
        );
    }, [store, stale, writing, processing]);

    return change;
}
