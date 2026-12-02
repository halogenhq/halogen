import { Link, usePage } from '@inertiajs/react';
import { FormRenderer } from '@/components/form-renderer';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { resourceCacheTag } from '@/lib/cache-tags';
import { useFormStore } from '@/lib/form-store';
import { recordKey } from '@/lib/record';
import type { Resource, ResourceRecord } from '@/types';

type Props = { resource: Resource; record?: ResourceRecord; optionLabels?: Record<string, string> };

/** The create form, or with a `record`, the edit form, which submits the form store's values as JSON. */
export function ResourceForm({ resource, record, optionLabels }: Props) {
    const { panel } = usePage().props;
    const base = `${panel.path}/${resource.slug}`;
    const store = useFormStore(resource.form.components, record ? 'edit' : 'create', record);

    return (
        <form
            onSubmit={(event) => {
                event.preventDefault();
                store.submit(record ? 'patch' : 'post', record ? `${base}/${recordKey(resource, record)}` : base, {
                    invalidateCacheTags: resourceCacheTag(resource.slug),
                });
            }}
            className="max-w-2xl rounded-lg border bg-card p-6"
        >
            <FieldGroup>
                <FormRenderer store={store} resourceUrl={base} optionLabels={optionLabels} />
                <div className="flex gap-2">
                    <Button type="submit" disabled={store.processing}>
                        {record ? 'Save changes' : `Create ${resource.modelLabel}`}
                    </Button>
                    <Button variant="outline" render={<Link href={base} />}>
                        Cancel
                    </Button>
                </div>
            </FieldGroup>
        </form>
    );
}
