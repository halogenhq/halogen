import { recordTitle, type RecordView as View } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { LoaderCircleIcon } from 'lucide-react';
import { useEffect } from 'react';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { RecordView } from '@/components/record-view';
import { DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { cn } from '@/lib/cn';
import { useJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';
import { modalWidth } from '@/lib/modal-width';

export type ViewModalProps = {
    /** The URL of the record's resource, whose `record-view` endpoint answers what the modal shows. */
    resourceUrl: string;
    recordKey: string;
    open: boolean;
    onOpenChange: (open: boolean) => void;
    /** Where the focus returns when the modal closes, or `null` for UI SDK's own return. */
    finalFocus: () => HTMLElement | null;
    /** Runs once the modal has closed and its animation has ended. */
    onClosed: () => void;
};

/**
 * The record's View page in a modal, for a `ViewAction` that opens in one or a row that previews its record: the
 * resource's `record-view` endpoint answers its infolist with every lazy section's entries, or its form read-only, under
 * the policy's `view`, in a dialog from `sm` up and a bottom sheet below it. When it doesn't answer, the user goes to
 * the page instead.
 */
export function ViewModal({ resourceUrl, recordKey, open, onOpenChange, finalFocus, onClosed }: ViewModalProps) {
    const t = useTranslator();
    const { data: view, error } = useJson<View>(`${resourceUrl}/record-view`, { params: { record: recordKey } });

    useEffect(() => {
        if (error !== undefined) router.visit(`${resourceUrl}/${encodeURIComponent(recordKey)}`);
    }, [error]);

    return (
        <ResponsiveDialog open={open} onOpenChange={onOpenChange} onOpenChangeComplete={(next) => !next && onClosed()}>
            <ResponsiveDialogContent className={cn('@container', modalWidth(null, '2xl'))} finalFocus={finalFocus}>
                {view ? (
                    <ModalView {...view} />
                ) : (
                    <DialogHeader>
                        <DialogTitle className="flex items-center gap-2">
                            <LoaderCircleIcon className="animate-spin" />
                            {t('resources.pages.view.breadcrumb')}
                        </DialogTitle>
                    </DialogHeader>
                )}
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}

function ModalView(props: View) {
    const t = useTranslator();
    return (
        <>
            <DialogHeader className="pe-8">
                <DialogTitle>
                    {t('resources.pages.view.title', { title: recordTitle(props.resource, props.record) })}
                </DialogTitle>
            </DialogHeader>
            <div className="min-h-0 flex-1 overflow-y-auto">
                <RecordView {...props} fillsPage={false} />
            </div>
        </>
    );
}
