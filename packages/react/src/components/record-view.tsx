import {
    recordKey,
    recordUrl,
    type ActionView,
    type EntryAction,
    type Infolist,
    type RecordView as View,
} from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { useActionRunner } from '@/components/actions/action-runner';
import { RecordActions } from '@/components/actions/record-actions';
import { FileProps, FORM_FILES, RECORD_FILES } from '@/components/files/file-refresh';
import { FormRenderer } from '@/components/form/form-renderer';
import { InfolistRenderer } from '@/components/infolist-renderer';
import { Suspense } from '@/components/suspense';
import { Skeleton } from '@/components/ui/skeleton';
import { useFormStore } from '@/hooks/use-form-store';
import { lazyExport } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';
import { usePanel } from '@/lib/panel-context';

// Only an infolist with translatable entries shows it.
const InfolistLocaleSwitcher = lazyExport(chunks.localeSwitcher, 'InfolistLocaleSwitcher');

// The record's page holds every entry in a card, and a modal holds them itself.
type Place = { fillsPage?: boolean; after?: ReactNode };

// Without an infolist, the form shows read-only, each field's value as an entry would, and nothing submits.
export function RecordView({ resource, fillsPage = true, after, ...props }: View & Place) {
    const { infolist } = resource;
    return (
        <FileProps value={fillsPage ? (infolist ? RECORD_FILES : FORM_FILES) : null}>
            {infolist ? (
                <RecordInfolist
                    resource={resource}
                    infolist={infolist}
                    fillsPage={fillsPage}
                    after={after}
                    {...props}
                />
            ) : (
                <>
                    <ReadOnlyForm resource={resource} fillsPage={fillsPage} {...props} />
                    {after}
                </>
            )}
        </FileProps>
    );
}

// The entries' suffix actions and the sections' header actions run on the record as its page's header actions do.
function RecordInfolist({
    resource,
    infolist,
    record,
    entryUrls,
    lazyEntries,
    fillsPage,
    after,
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
            {infolist.locales && fillsPage && (
                <Suspense fallback={<Skeleton aria-hidden="true" className="h-7 w-48" />}>
                    <InfolistLocaleSwitcher locales={infolist.locales} />
                </Suspense>
            )}
            <InfolistRenderer
                infolist={infolist}
                record={record}
                entryUrls={entryUrls}
                lazyEntries={lazyEntries}
                renderSuffixAction={recordAction(undefined, true)}
                renderHeaderAction={recordAction('button')}
                fillsPage={fillsPage}
                after={after}
            />
            {runner.modal}
        </>
    );
}

function ReadOnlyForm({
    resource,
    record,
    optionLabels,
    fileUrls,
    downloadUrls,
    fileDetails,
    entryUrls,
    fillsPage,
}: View & Place) {
    const panel = usePanel();
    const { url } = usePage();
    const key = recordKey(resource, record);
    const store = useFormStore({
        components: resource.form.components,
        operation: 'view',
        record,
        entryStatesOn: 'view',
        locales: resource.form.locales,
        address: url,
    });
    return (
        <FormRenderer
            store={store}
            resourceUrl={`${panel.path}/${resource.slug}`}
            optionLabels={optionLabels}
            recordKey={key}
            entryUrls={entryUrls}
            columns={resource.form.columns}
            files={{
                target: { resource: resource.slug, record: key },
                urls: fileUrls,
                downloadUrls,
                details: fileDetails,
            }}
            tableOfContents={resource.form.tableOfContents}
            fillsPage={fillsPage}
        />
    );
}
