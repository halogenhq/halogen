import {
    recordKey,
    recordUrl,
    type ActionView,
    type EntryAction,
    type EntryStates,
    type FileUrls,
    type Infolist,
    type OptionLabels,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { useActionRunner } from '@/components/actions/action-runner';
import { RecordActions } from '@/components/actions/record-actions';
import { FormRenderer } from '@/components/form/form-renderer';
import { InfolistRenderer } from '@/components/infolist-renderer';
import { useFormStore } from '@/hooks/use-form-store';

export type RecordViewProps = {
    resource: Resource;
    /** The record, with the states of the entries that the page shows outside lazy sections. */
    record: ResourceRecord;
    /** The labels of the records that the form's relationship fields have chosen, which only the form needs. */
    optionLabels?: OptionLabels;
    /** The URLs of the files that the form's file fields hold, by field and then by path, which only the form needs. */
    fileUrls?: FileUrls;
    /** The URLs that the record's entries link to, by name. */
    entryUrls: Record<string, string>;
    /** The states of the entries of the infolist's lazy sections that have loaded, by section key. */
    lazyEntries?: Record<string, EntryStates>;
};

/** Where a record view shows: on its page, which holds every entry in a card, or in a modal, which holds them itself. */
type Place = { fillsPage?: boolean };

/**
 * What the View page shows of a record: the resource's infolist, or without one, its form read-only, where each field
 * shows its value as an entry would, and nothing submits.
 */
export function RecordView({ resource, fillsPage = true, ...props }: RecordViewProps & Place) {
    if (resource.infolist) {
        return <RecordInfolist resource={resource} infolist={resource.infolist} fillsPage={fillsPage} {...props} />;
    }
    return <ReadOnlyForm resource={resource} fillsPage={fillsPage} {...props} />;
}

/**
 * The infolist of the record, whose entries' suffix actions and sections' header actions run on the record as its
 * page's header actions do, with the modal that they open.
 */
function RecordInfolist({
    resource,
    infolist,
    record,
    entryUrls,
    lazyEntries,
    fillsPage,
}: RecordViewProps & Place & { infolist: Infolist }) {
    const { panel } = usePage().props;
    const base = `${panel.path}/${resource.slug}`;
    const runner = useActionRunner(resource.slug, base, undefined, 'resource');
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

function ReadOnlyForm({ resource, record, optionLabels, fileUrls, entryUrls, fillsPage }: RecordViewProps & Place) {
    const { panel } = usePage().props;
    const store = useFormStore({ components: resource.form.components, operation: 'view', record });
    return (
        <FormRenderer
            store={store}
            resourceUrl={`${panel.path}/${resource.slug}`}
            optionLabels={optionLabels}
            entryUrls={entryUrls}
            columns={resource.form.columns}
            files={{ target: { resource: resource.slug, record: recordKey(resource, record) }, urls: fileUrls }}
            tableOfContents={resource.form.tableOfContents}
            fillsPage={fillsPage}
        />
    );
}
