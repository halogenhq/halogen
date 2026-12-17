import {
    addressInLocale,
    recordKey,
    recordUrl,
    startingLocale,
    type ActionView,
    type EntryAction,
    type FormLocales,
    type Infolist,
    type RecordView as View,
} from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { useActionRunner } from '@/components/actions/action-runner';
import { RecordActions } from '@/components/actions/record-actions';
import { FormRenderer } from '@/components/form/form-renderer';
import { InfolistRenderer } from '@/components/infolist-renderer';
import { Suspense } from '@/components/suspense';
import { Skeleton } from '@/components/ui/skeleton';
import { useFormStore } from '@/hooks/use-form-store';
import { useLocaleInAddress } from '@/hooks/use-locale-in-address';
import { lazyExport } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';
import { usePanel } from '@/lib/panel-context';

// Only an infolist with translatable entries shows it.
const ContentLocaleSwitcher = lazyExport(chunks.localeSwitcher, 'ContentLocaleSwitcher');

// The record's page holds every entry in a card, and a modal holds them itself.
type Place = { fillsPage?: boolean };

// Without an infolist, the form shows read-only, each field's value as an entry would, and nothing submits.
export function RecordView({ resource, fillsPage = true, ...props }: View & Place) {
    if (resource.infolist) {
        return <RecordInfolist resource={resource} infolist={resource.infolist} fillsPage={fillsPage} {...props} />;
    }
    return <ReadOnlyForm resource={resource} fillsPage={fillsPage} {...props} />;
}

// The entries' suffix actions and the sections' header actions run on the record as its page's header actions do.
function RecordInfolist({
    resource,
    infolist,
    record,
    entryUrls,
    lazyEntries,
    fillsPage,
}: View & Place & { infolist: Infolist }) {
    const panel = usePanel();
    const base = `${panel.path}/${resource.slug}`;
    const runner = useActionRunner({ slug: resource.slug, resourceUrl: base, uploads: { resource: resource.slug } });
    const recordAction =
        (view?: ActionView, inline?: boolean) =>
        ({ action, state }: EntryAction) =>
            state && (
                <RecordActions
                    // The page's header already binds the action's keys, which a second binding would take from it.
                    items={[{ ...action, keyBindings: undefined }]}
                    states={{ [action.name]: state }}
                    resource={resource}
                    record={record}
                    recordUrl={recordUrl(base, resource, record)}
                    resourceUrl={base}
                    runner={runner}
                    view={view ?? (action.icon ? 'iconButton' : 'link')}
                    inline={inline}
                />
            );
    return (
        <>
            {infolist.locales && fillsPage && <InfolistLocales locales={infolist.locales} />}
            <InfolistRenderer
                infolist={infolist}
                record={record}
                entryUrls={entryUrls}
                lazyEntries={lazyEntries}
                renderSuffixAction={recordAction(undefined, true)}
                renderHeaderAction={recordAction('button')}
                fillsPage={fillsPage}
            />
            {runner.modal}
        </>
    );
}

// The server reads the translatable entries in the page's `?locale=`, so a switch visits the page in another.
function InfolistLocales({ locales }: { locales: FormLocales }) {
    const { url } = usePage();
    const shown = startingLocale(locales, url) ?? locales.active;
    return (
        <Suspense fallback={<Skeleton aria-hidden="true" className="h-control w-48" />}>
            <ContentLocaleSwitcher
                locales={locales.available}
                value={shown}
                onChange={(locale) =>
                    router.visit(addressInLocale(url, locale), {
                        preserveScroll: true,
                        preserveState: true,
                        replace: true,
                    })
                }
            />
        </Suspense>
    );
}

function ReadOnlyForm({ resource, record, optionLabels, fileUrls, downloadUrls, entryUrls, fillsPage }: View & Place) {
    const panel = usePanel();
    const { url } = usePage();
    const store = useFormStore({
        components: resource.form.components,
        operation: 'view',
        record,
        locales: resource.form.locales,
        address: url,
    });
    // A modal leaves its page's address as it is.
    useLocaleInAddress(store, fillsPage ? resource.form.locales : undefined);
    return (
        <FormRenderer
            store={store}
            resourceUrl={`${panel.path}/${resource.slug}`}
            optionLabels={optionLabels}
            entryUrls={entryUrls}
            columns={resource.form.columns}
            files={{
                target: { resource: resource.slug, record: recordKey(resource, record) },
                urls: fileUrls,
                downloadUrls,
            }}
            tableOfContents={resource.form.tableOfContents}
            fillsPage={fillsPage}
        />
    );
}
