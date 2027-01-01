import { router } from '@inertiajs/core';
import { RECORDS_CHANGED } from './broadcast-events';
import type { PresenceMember, RecordsChanged, ResourceRecord } from './contract.gen';
import type { FormStore } from './form-store';
import type { FormValues } from './form-values';
import { isOutdated, isWriting, subscribeToVisits, yieldToWrites } from './writes';

// The last write that another user made of the record.
export type RecordChange = {
    // When the writer is on the record's presence channel.
    by?: PresenceMember;
    deleted: boolean;
};

type LiveRecord = {
    subscribe: (listener: () => void) => () => void;
    // The same object until another write.
    getSnapshot: () => RecordChange | null;
    // Merges what the others save of a record of `resource` into the form, until the function that it returns runs.
    // `member` finds a writer on the record's presence channel by their key.
    follow: (resource: string, member: (id: unknown) => PresenceMember | undefined) => () => void;
};

// A live record form (S-CA-01, S-CA-05, S-CA-06, D55): the edit page's `record` prop is live on the record's channel,
// and each save that another browser makes reloads it with the states of the page's actions, whose versions follow the
// record's, so that the user's projection and policy still run on the server, and the form merges it field by field.
//
// The form holds back the reload that Inertia would make, and reloads the record itself once no write is in flight, from
// the values it has as the reload begins, so that the text typed while it runs stays. A write that overtakes the reload
// may save over the version it read, so the reload starts again after it. A deleted record isn't reloaded, nor is any
// other prop of its page from then on.
export function createLiveRecord(form: FormStore): LiveRecord {
    const listeners = new Set<() => void>();
    let change: RecordChange | null = null;
    // The page comes from the history as it was before a write of this tab.
    let stale = isOutdated();

    const merge = () => {
        if (!stale || isWriting() || form.getSnapshot().processing) return;
        stale = false;
        let snapshot: FormValues = {};
        router.reload(
            yieldToWrites({
                only: ['record', 'actionStates'],
                onStart: () => {
                    snapshot = form.getSnapshot().values;
                },
                onSuccess: (page) => {
                    const { record } = page.props as { record?: ResourceRecord };
                    if (record) form.mergeRecord(record, snapshot);
                },
                onCancel: () => {
                    stale = true;
                },
            }),
        );
    };

    return {
        subscribe: (listener) => {
            listeners.add(listener);
            return () => listeners.delete(listener);
        },
        getSnapshot: () => change,
        follow: (resource, member) => {
            const stops = [
                router.on('live', ({ detail }) => {
                    if (detail.event !== RECORDS_CHANGED || !detail.props.includes('record')) return;
                    const written = detail.payload as Partial<RecordsChanged>;
                    if (written.resource !== resource) return;
                    // The delete stands for the rest of the page, past what comes after it, such as the run of the
                    // action that deleted the record, which tells the record's channel too.
                    if (change?.deleted) return false;
                    change = { by: member(written.actor), deleted: written.deleted === true };
                    listeners.forEach((listener) => listener());
                    if (!change.deleted) {
                        stale = true;
                        merge();
                    }
                    return false;
                }),
                // Once the record is gone, so is its page: a reload of any of the page's props, such as the
                // navigation's badges, which the same delete makes live, or a poll, would answer 404 and take the
                // form's place with the error page.
                router.on('before', ({ detail: { visit } }) => {
                    const partial = visit.only.length > 0 || visit.except.length > 0;
                    if (change?.deleted && partial && visit.url.pathname === window.location.pathname) return false;
                }),
                subscribeToVisits(merge),
                form.subscribe(merge),
            ];
            merge();
            return () => stops.forEach((stop) => stop());
        },
    };
}
