import { recordTitle, type RecordView as View } from '@halogenhq/core';
import { LoaderCircleIcon } from 'lucide-react';
import { recordHeading } from '@/components/actions/builtin-actions';
import type { ViewModalProps } from '@/components/actions/view-modal';
import {
    DIALOG_BODY,
    ResponsiveDialog,
    ResponsiveDialogContent,
    SHEET_BODY,
} from '@/components/patterns/responsive-dialog';
import { SheetContent } from '@/components/patterns/sheet';
import { RecordView } from '@/components/record-view';
import { DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Sheet, SheetDescription, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { modalWidth } from '@/lib/modal-width';

// Without it, the record is still loading.
type Props = Omit<ViewModalProps, 'resourceUrl' | 'recordKey'> & { view?: View };

// A dialog from `sm` up and a bottom sheet below it, or the action's slide-over.
export function RecordViewModal({ view, action, open, onOpenChange, finalFocus, onClosed }: Props) {
    const t = useTranslator();
    const root = { open, onOpenChange, onOpenChangeComplete: (next: boolean) => !next && onClosed() };
    const title = view && recordTitle(view.resource, view.record);
    const heading = view ? (
        ((action && recordHeading(action, t, title)) ?? t('resources.pages.view.title', { title: title ?? '' }))
    ) : (
        <span className="flex items-center gap-2">
            <LoaderCircleIcon className="animate-spin" />
            {t('resources.pages.view.breadcrumb')}
        </span>
    );
    const description = view && action?.modalDescription;
    const body = (className: string) =>
        view && (
            <div className={className}>
                <RecordView {...view} fillsPage={false} />
            </div>
        );

    if (action?.slideOver) {
        const rtl = document.documentElement.dir === 'rtl';
        const side = (action.slideOverPosition === 'start') !== rtl ? 'left' : 'right';
        return (
            <Sheet {...root}>
                <SheetContent
                    side={side}
                    className={cn('@container', modalWidth(action.modalWidth, 'md'))}
                    finalFocus={finalFocus}
                >
                    <SheetHeader className="pe-12">
                        <SheetTitle>{heading}</SheetTitle>
                        {description && <SheetDescription>{description}</SheetDescription>}
                    </SheetHeader>
                    {body(SHEET_BODY)}
                </SheetContent>
            </Sheet>
        );
    }
    return (
        <ResponsiveDialog {...root}>
            <ResponsiveDialogContent
                className={cn('@container', modalWidth(action?.modalWidth, '2xl'))}
                finalFocus={finalFocus}
            >
                <DialogHeader className="pe-8">
                    <DialogTitle>{heading}</DialogTitle>
                    {description && <DialogDescription>{description}</DialogDescription>}
                </DialogHeader>
                {body(DIALOG_BODY)}
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}
