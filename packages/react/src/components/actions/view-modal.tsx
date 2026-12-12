import { recordTitle } from '@halogenhq/core';
import type { Page } from '@inertiajs/core';
import { http, router, usePage } from '@inertiajs/react';
import { LoaderCircleIcon } from 'lucide-react';
import { useEffect, useState } from 'react';
import { pathOf } from '@/components/actions/action-trigger';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { RecordView, type RecordViewProps } from '@/components/record-view';
import { DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { modalWidth } from '@/lib/modal-width';

export type ViewModalProps = {
    /** The record's View page. */
    url: string;
    open: boolean;
    onOpenChange: (open: boolean) => void;
    /** Where the focus returns when the modal closes, or `null` for UI SDK's own return. */
    finalFocus: () => HTMLElement | null;
    /** Runs once the modal has closed and its animation has ended. */
    onClosed: () => void;
};

/**
 * The record's View page in a modal, for a `ViewAction` that opens in one: the page's resource, record, option labels,
 * file URLs and entries come as a partial reload of the page, which the server authorizes as a visit, and show its
 * infolist, or its form read-only, in a dialog from `sm` up and a bottom sheet below it. When they don't come, the user
 * goes to the page instead.
 */
export function ViewModal({ url, open, onOpenChange, finalFocus, onClosed }: ViewModalProps) {
    const t = useTranslator();
    const { version } = usePage();
    // The props that the partial reload asks for, with the states of every lazy section's entries at once.
    const [view, setView] = useState<RecordViewProps | null>(null);
    const path = pathOf(url);

    useEffect(() => {
        setView(null);
        const controller = new AbortController();
        // Inertia's client, which sends the XSRF token and runs the app's request handlers.
        http.getClient()
            .request({
                method: 'get',
                url: path,
                headers: {
                    'X-Inertia': 'true',
                    ...(version ? { 'X-Inertia-Version': version } : {}),
                    'X-Inertia-Partial-Component': 'Halogen/Resources/View',
                    'X-Inertia-Partial-Data': 'resource,record,optionLabels,fileUrls,entryUrls,lazyEntries',
                },
                signal: controller.signal,
            })
            .then((response) => setView((JSON.parse(response.data) as Page<RecordViewProps>).props))
            .catch(() => {
                if (!controller.signal.aborted) router.visit(path);
            });
        return () => controller.abort();
    }, [path]);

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

function ModalView(props: RecordViewProps) {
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
