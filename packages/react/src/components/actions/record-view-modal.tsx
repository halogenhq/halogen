import { recordTitle, type RecordView as View } from '@halogenhq/core';
import { useRef } from 'react';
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
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { modalWidth } from '@/lib/modal-width';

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
    const body = (className: string) => (
        <div className={className} aria-busy={!view || undefined}>
            {view ? (
                <RecordView {...view} fillsPage={false} />
            ) : (
                <>
                    <span className="sr-only">{t('actions.modal.loading', { label: heading })}</span>
                    <EntriesSkeleton />
                </>
            )}
        </div>
    );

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
                    {body(SHEET_BODY)}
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
                {body(DIALOG_BODY)}
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}

// The page of the list doesn't hold the record's entries, so a few stand for them.
function EntriesSkeleton() {
    return (
        <div aria-hidden="true" className="flex flex-col gap-field">
            {['w-1/2', 'w-3/4', 'w-1/3', 'w-2/3'].map((width) => (
                <div key={width} className="flex flex-col gap-1">
                    <Skeleton className="h-4 w-20" />
                    <Skeleton className={cn('h-5', width)} />
                </div>
            ))}
        </div>
    );
}
