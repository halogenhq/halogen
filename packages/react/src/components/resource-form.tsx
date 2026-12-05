import { Link, usePage } from '@inertiajs/react';
import { ConflictDialog } from '@/components/conflict-dialog';
import { FormRenderer } from '@/components/form-renderer';
import { WizardActions } from '@/components/layouts/wizard';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { useUnsavedChanges } from '@/hooks/use-unsaved-changes';
import { resourceCacheTag } from '@/lib/cache-tags';
import { useFormStore, type ActionsEndpoint, type FormEndpoint, type LiveEndpoint } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';
import { recordKey, recordUrl } from '@/lib/record';
import { failed } from '@/lib/writes';
import {
    isBuiltin,
    isLayout,
    type AnyComponent,
    type FileUrls,
    type OptionLabels,
    type RecordActionState,
    type Resource,
    type ResourceRecord,
} from '@/types';

type Props = {
    resource: Resource;
    record?: ResourceRecord;
    optionLabels?: OptionLabels;
    fileUrls?: FileUrls;
    /** The URLs that the record's entries link to, by name. */
    entryUrls?: Record<string, string>;
    /** What each of the form's actions that run on the server is for the user, by name. */
    formActions?: Record<string, RecordActionState>;
};

/** The name of the submit button that creates the record and returns to a blank create form. */
const ANOTHER = 'another';

/**
 * The create form, or with a `record`, the edit form, which submits the form store's values as JSON, once its file
 * fields have uploaded their files. An edit that
 * another save overtook asks which values to keep where both changed a field, in a dialog that renders in a portal
 * outside the form element. A form with a wizard shows its buttons in the wizard, and its submit buttons on the last
 * step only.
 */
export function ResourceForm({ resource, record, optionLabels, fileUrls, entryUrls, formActions = {} }: Props) {
    const { panel } = usePage().props;
    const t = useTranslator();
    const base = `${panel.path}/${resource.slug}`;
    const invalidateCacheTags = resourceCacheTag(resource.slug);
    const endpoint: FormEndpoint = record
        ? { method: 'patch', url: recordUrl(base, resource, record), options: { invalidateCacheTags } }
        : { method: 'post', url: base };
    const live: LiveEndpoint = record
        ? { url: `${base}/form-state`, action: 'update', key: recordKey(resource, record) }
        : { url: `${base}/form-state`, action: 'create' };
    const actions: ActionsEndpoint = { ...live, url: `${base}/form-actions`, states: formActions };
    const store = useFormStore(resource.form.components, record ? 'edit' : 'create', record, endpoint, live, actions);
    useUnsavedChanges(store.isDirty);

    const submit = (
        <>
            <Button type="submit" disabled={store.processing || store.uploading}>
                {t(record ? 'resources.form.save' : 'resources.form.create')}
            </Button>
            {!record && resource.table.createAnother && (
                <Button type="submit" name={ANOTHER} variant="outline" disabled={store.processing || store.uploading}>
                    {t('resources.form.create_another')}
                </Button>
            )}
        </>
    );
    const cancel = (
        <Button variant="outline" render={<Link href={base} />}>
            {t('actions.cancel')}
        </Button>
    );

    return (
        <form
            onSubmit={(event) => {
                event.preventDefault();
                if (record) {
                    store.submit(endpoint.method, endpoint.url, { invalidateCacheTags });
                } else if ((event.nativeEvent as SubmitEvent).submitter?.getAttribute('name') === ANOTHER) {
                    // The server returns to this page, whose form then starts over blank unless the save failed.
                    store.submit('post', `${base}?_another=1`, {
                        invalidateCacheTags,
                        preserveState: (page) => Object.keys(page.props.errors ?? {}).length > 0 || failed(page),
                    });
                } else {
                    store.submit(endpoint.method, endpoint.url, { invalidateCacheTags });
                }
            }}
            className="max-w-2xl rounded-lg border bg-card p-6"
        >
            <FieldGroup>
                <WizardActions value={{ submit, cancel }}>
                    <FormRenderer
                        store={store}
                        resourceUrl={base}
                        optionLabels={optionLabels}
                        entryUrls={entryUrls}
                        columns={resource.form.columns}
                        recordKey={record ? recordKey(resource, record) : undefined}
                        files={{ resource: resource.slug, urls: fileUrls }}
                    />
                </WizardActions>
                {!hasWizard(resource.form.components) && (
                    <div className="flex flex-wrap gap-2">
                        {submit}
                        {cancel}
                    </div>
                )}
            </FieldGroup>
            {store.conflicts.length > 0 && (
                <ConflictDialog
                    conflicts={store.conflicts}
                    onResolve={store.resolveConflicts}
                    onDismiss={store.dismissConflicts}
                />
            )}
        </form>
    );
}

/** Whether a wizard is among `components`, inside layouts or not, which then shows the form's buttons. */
export function hasWizard(components: AnyComponent[]): boolean {
    return components.some(
        (component) =>
            isBuiltin(component) &&
            isLayout(component) &&
            (component.component === 'Wizard' || hasWizard(component.children)),
    );
}
