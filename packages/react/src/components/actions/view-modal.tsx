import type { Action, RecordView } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { useEffect } from 'react';
import { chunks } from '@/components/actions/action-chunks';
import { Suspense } from '@/components/suspense';
import { useJson } from '@/lib/http';
import { lazyExport } from '@/lib/lazy';

const RecordViewModal = lazyExport(chunks.view, 'RecordViewModal');

export type ViewModalProps = {
    // The URL of the record's resource, under which the record's `record-view` answers what the modal shows.
    resourceUrl: string;
    recordKey: string;
    // The record's title as its row shows it, which the heading names while the record loads.
    record?: string;
    // Whose words, width and slide-over the modal takes. A row that previews its record has none.
    action?: Action;
    open: boolean;
    onOpenChange: (open: boolean) => void;
    // Where the focus returns when the modal closes, or `null` for UI SDK's own return.
    finalFocus: () => HTMLElement | null;
    // Runs once the modal has closed and its animation has ended.
    onClosed: () => void;
};

// The record's View page in a modal, for a `ViewAction` that opens in one or a row that previews its record: the
// record's `record-view` endpoint answers its infolist with every lazy section's entries, or its form read-only,
// under the policy's `view`. The read starts as the modal opens, beside the modal's code rather than after it. When it
// doesn't answer, the user goes to the page instead.
export function ViewModal({ resourceUrl, recordKey, ...modal }: ViewModalProps) {
    const url = `${resourceUrl}/${encodeURIComponent(recordKey)}`;
    const { data: view, error } = useJson<RecordView>(`${url}/record-view`);

    useEffect(() => {
        if (error !== undefined) router.visit(url);
    }, [error, url]);

    return (
        <Suspense>
            <RecordViewModal view={view} {...modal} />
        </Suspense>
    );
}
