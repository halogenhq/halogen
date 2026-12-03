import type { Page } from '@inertiajs/core';
import { http, router, usePage } from '@inertiajs/react';
import { LoaderCircleIcon } from 'lucide-react';
import { useEffect, useState } from 'react';
import { pathOf } from '@/components/actions/action-trigger';
import { FormRenderer } from '@/components/form-renderer';
import { Dialog, DialogContent, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { useFormStore } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';
import { recordTitle } from '@/lib/record';
import type { OptionLabels, Resource, ResourceRecord } from '@/types';

/** What the modal shows of the View page: the props that its partial reload asks for. */
type ViewProps = { resource: Resource; record: ResourceRecord; optionLabels: OptionLabels };

export type ViewModalProps = {
    /** The record's View page. */
    url: string;
    open: boolean;
    onOpenChange: (open: boolean) => void;
    /** Where the focus returns when the modal closes. */
    finalFocus: () => HTMLElement | false;
    /** Runs once the modal has closed and its animation has ended. */
    onClosed: () => void;
};

/**
 * The record's View page in a modal, for a `ViewAction` that opens in one: the page's resource, record and option
 * labels come as a partial reload of the page, which the server authorizes as a visit, and show read-only. When they
 * don't come, the user goes to the page instead.
 */
export function ViewModal({ url, open, onOpenChange, finalFocus, onClosed }: ViewModalProps) {
    const t = useTranslator();
    const { version } = usePage();
    const [view, setView] = useState<ViewProps | null>(null);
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
                    'X-Inertia-Partial-Data': 'resource,record,optionLabels',
                },
                signal: controller.signal,
            })
            .then((response) => setView((JSON.parse(response.data) as Page<ViewProps>).props))
            .catch(() => {
                if (!controller.signal.aborted) router.visit(path);
            });
        return () => controller.abort();
    }, [path]);

    return (
        <Dialog open={open} onOpenChange={onOpenChange} onOpenChangeComplete={(next) => !next && onClosed()}>
            <DialogContent className="sm:max-w-2xl!" finalFocus={finalFocus}>
                {view ? (
                    <RecordView {...view} />
                ) : (
                    <DialogHeader>
                        <DialogTitle className="flex items-center gap-2">
                            <LoaderCircleIcon className="animate-spin" />
                            {t('resources.pages.view.breadcrumb')}
                        </DialogTitle>
                    </DialogHeader>
                )}
            </DialogContent>
        </Dialog>
    );
}

function RecordView({ resource, record, optionLabels }: ViewProps) {
    const t = useTranslator();
    const { panel } = usePage().props;
    const store = useFormStore(resource.form.components, 'view', record);
    return (
        <>
            <DialogHeader className="pr-8">
                <DialogTitle>{t('resources.pages.view.title', { title: recordTitle(resource, record) })}</DialogTitle>
            </DialogHeader>
            <div className="max-h-[60vh] overflow-y-auto">
                <FormRenderer
                    store={store}
                    resourceUrl={`${panel.path}/${resource.slug}`}
                    optionLabels={optionLabels}
                    columns={resource.form.columns}
                />
            </div>
        </>
    );
}
