import { recordTitle, type RecordView as View, modalWidth } from '@halogenhq/core';
import { recordHeading } from '@halogenhq/core/action-items';
import { useRef } from 'react';
import { RecordViewBody } from '@/components/actions/record-view-body';
import type { ViewModalProps } from '@/components/actions/view-modal';
import {
    DIALOG_BODY,
    ResponsiveDialog,
    ResponsiveDialogContent,
    SHEET_BODY,
} from '@/components/patterns/responsive-dialog';
import { SheetContent } from '@/components/patterns/sheet';
import { DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Sheet, SheetDescription, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// Without it, the record is still loading.
type Props = Omit<ViewModalProps, 'resourceUrl' | 'recordKey'> & { view?: View };

// A dialog from `sm` up and a bottom sheet below it, or the action's slide-over.
export function RecordViewModal({ view, record, action, open, onOpenChange, finalFocus, onClosed }: Props) {
    const t = useTranslator();
    const root = { open, onOpenChange, onOpenChangeComplete: (next: boolean) => !next && onClosed() };
    const headingRef = useRef<HTMLHeadingElement>(null);
    const initialFocus = () => headingRef.current;
    const title = view ? recordTitle(view.resource, view.record) : record;
    const heading =
        (action && recordHeading(action, t, title)) ??
        (title === undefined ? t('resources.pages.view.breadcrumb') : t('resources.pages.view.title', { title }));
    const description = action?.modalDescription;

    if (action?.slideOver) {
        const rtl = document.documentElement.dir === 'rtl';
        const side = rtl ? 'left' : 'right';
        return (
            <Sheet {...root}>
                <SheetContent
                    side={side}
                    className={cn('@container', modalWidth(action.modalWidth, 'md'))}
                    initialFocus={initialFocus}
                    finalFocus={finalFocus}
                >
                    <SheetHeader className="pe-12">
                        <SheetTitle ref={headingRef} tabIndex={-1} className="outline-none">
                            {heading}
                        </SheetTitle>
                        {description && <SheetDescription>{description}</SheetDescription>}
                    </SheetHeader>
                    <RecordViewBody view={view} heading={heading} className={SHEET_BODY} />
                </SheetContent>
            </Sheet>
        );
    }
    return (
        <ResponsiveDialog {...root}>
            <ResponsiveDialogContent
                className={cn('@container', modalWidth(action?.modalWidth, '2xl'))}
                initialFocus={initialFocus}
                finalFocus={finalFocus}
            >
                <DialogHeader className="pe-8">
                    <DialogTitle ref={headingRef} tabIndex={-1} className="leading-snug outline-none">
                        {heading}
                    </DialogTitle>
                    {description && <DialogDescription>{description}</DialogDescription>}
                </DialogHeader>
                <RecordViewBody view={view} heading={heading} className={DIALOG_BODY} />
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}
