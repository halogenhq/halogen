import { Form, Link, usePage } from '@inertiajs/react';
import { FormRenderer, transformFormData } from '@/components/form-renderer';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { resourceCacheTag } from '@/lib/cache-tags';
import { recordKey } from '@/lib/record';
import type { Resource, ResourceRecord } from '@/types';

type Props = { resource: Resource; record?: ResourceRecord; optionLabels?: Record<string, string> };

export function ResourceForm({ resource, record, optionLabels }: Props) {
    const { panel } = usePage().props;
    const base = `${panel.path}/${resource.slug}`;
    const operation = record ? 'edit' : 'create';
    const action = record ? `${base}/${recordKey(resource, record)}` : base;
    const { components } = resource.form;

    return (
        <Form
            action={action}
            method={record ? 'patch' : 'post'}
            invalidateCacheTags={resourceCacheTag(resource.slug)}
            transform={(data) => transformFormData(components, operation, data)}
            className="max-w-2xl rounded-lg border bg-card p-6"
        >
            {({ errors, processing }) => (
                <FieldGroup>
                    <FormRenderer
                        components={components}
                        operation={operation}
                        record={record}
                        errors={errors}
                        resourceUrl={base}
                        optionLabels={optionLabels}
                    />
                    <div className="flex gap-2">
                        <Button type="submit" disabled={processing}>
                            {record ? 'Save changes' : `Create ${resource.modelLabel}`}
                        </Button>
                        <Button variant="outline" render={<Link href={base} />}>
                            Cancel
                        </Button>
                    </div>
                </FieldGroup>
            )}
        </Form>
    );
}
