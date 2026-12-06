import type { EntryStates, FileUrls, OptionLabels, Resource, ResourceRecord } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { FormRenderer } from '@/components/form-renderer';
import { InfolistRenderer } from '@/components/infolist-renderer';
import { useFormStore } from '@/lib/form-store';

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

/**
 * What the View page shows of a record: the resource's infolist, or without one, its form read-only, where every
 * field shows its value, disabled, and nothing submits.
 */
export function RecordView({ resource, ...props }: RecordViewProps) {
    if (resource.infolist) {
        return (
            <InfolistRenderer
                infolist={resource.infolist}
                record={props.record}
                entryUrls={props.entryUrls}
                lazyEntries={props.lazyEntries}
            />
        );
    }
    return <ReadOnlyForm resource={resource} {...props} />;
}

function ReadOnlyForm({ resource, record, optionLabels, fileUrls, entryUrls }: RecordViewProps) {
    const { panel } = usePage().props;
    const store = useFormStore(resource.form.components, 'view', record);
    return (
        <FormRenderer
            store={store}
            resourceUrl={`${panel.path}/${resource.slug}`}
            optionLabels={optionLabels}
            entryUrls={entryUrls}
            columns={resource.form.columns}
            files={{ resource: resource.slug, urls: fileUrls }}
            tableOfContents={resource.form.tableOfContents}
            fillsPage
        />
    );
}
