import { recordTitle, type RecordView as View } from '@halogenhq/core';
import { LoaderCircleIcon } from 'lucide-react';
import type { ViewModalProps } from '@/components/actions/view-modal';
import { DIALOG_BODY, ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { RecordView } from '@/components/record-view';
import { DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { modalWidth } from '@/lib/modal-width';

// Without it, the record is still loading.
type Props = Omit<ViewModalProps, 'resourceUrl' | 'recordKey'> & { view?: View };

// A dialog from `sm` up and a bottom sheet below it.
export function RecordViewModal({ view, open, onOpenChange, finalFocus, onClosed }: Props) {
    const t = useTranslator();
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
            <div className={DIALOG_BODY}>
                <RecordView {...props} fillsPage={false} />
            </div>
        </>
    );
}
