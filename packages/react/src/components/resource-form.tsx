import { Link, usePage } from '@inertiajs/react';
import { ConflictDialog } from '@/components/conflict-dialog';
import { FormRenderer } from '@/components/form-renderer';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { resourceCacheTag } from '@/lib/cache-tags';
import { useFormStore } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';
import { recordUrl } from '@/lib/record';
import type { Resource, ResourceRecord } from '@/types';

type Props = { resource: Resource; record?: ResourceRecord; optionLabels?: Record<string, string> };

/** The name of the submit button that creates the record and returns to a blank create form. */
const ANOTHER = 'another';

/**
 * The create form, or with a `record`, the edit form, which submits the form store's values as JSON. An edit that
 * another save overtook asks which values to keep where both changed a field, in a dialog that renders in a portal
 * outside the form element.
 */
export function ResourceForm({ resource, record, optionLabels }: Props) {
    const { panel } = usePage().props;
    const t = useTranslator();
    const base = `${panel.path}/${resource.slug}`;
    const store = useFormStore(resource.form.components, record ? 'edit' : 'create', record);
    const invalidateCacheTags = resourceCacheTag(resource.slug);

    return (
        <form
            onSubmit={(event) => {
                event.preventDefault();
                if (record) {
                    store.submit('patch', recordUrl(base, resource, record), { invalidateCacheTags });
                } else if ((event.nativeEvent as SubmitEvent).submitter?.getAttribute('name') === ANOTHER) {
                    // The server returns to this page, whose form then starts over blank unless the save failed.
                    store.submit('post', `${base}?_another=1`, { invalidateCacheTags, preserveState: 'errors' });
                } else {
                    store.submit('post', base, { invalidateCacheTags });
                }
            }}
            className="max-w-2xl rounded-lg border bg-card p-6"
        >
            <FieldGroup>
                <FormRenderer
                    store={store}
                    resourceUrl={base}
                    optionLabels={optionLabels}
                    columns={resource.form.columns}
                />
                <div className="flex gap-2">
                    <Button type="submit" disabled={store.processing}>
                        {t(record ? 'resources.form.save' : 'resources.form.create')}
                    </Button>
                    {!record && resource.table.createAnother && (
                        <Button type="submit" name={ANOTHER} variant="outline" disabled={store.processing}>
                            {t('resources.form.create_another')}
                        </Button>
                    )}
                    <Button variant="outline" render={<Link href={base} />}>
                        {t('actions.cancel')}
                    </Button>
                </div>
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
