import { Form, Link, usePage } from '@inertiajs/react';
import { Button } from '@/components/ui/button';
import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import type { Resource, ResourceRecord } from '@/types';

type Props = { resource: Resource; record?: ResourceRecord };

export function ResourceForm({ resource, record }: Props) {
    const { panel } = usePage().props;
    const base = `${panel.path}/${resource.slug}`;
    const operation = record ? 'edit' : 'create';
    const fields = resource.fields.filter((field) => field.hiddenOn !== operation);
    const action = record ? `${base}/${String(record[resource.recordKey])}` : base;

    return (
        <Form action={action} method={record ? 'patch' : 'post'} className="max-w-2xl rounded-lg border bg-card p-6">
            {({ errors, processing }) => (
                <FieldGroup>
                    {fields.map((field) => (
                        <Field key={field.name} data-invalid={!!errors[field.name]}>
                            <FieldLabel htmlFor={field.name}>{field.label}</FieldLabel>
                            <Input
                                id={field.name}
                                name={field.name}
                                type={field.type}
                                required={field.required}
                                defaultValue={
                                    field.type === 'password' ? undefined : String(record?.[field.name] ?? '')
                                }
                                autoComplete={field.type === 'password' ? 'new-password' : undefined}
                                aria-invalid={!!errors[field.name]}
                            />
                            <FieldError>{errors[field.name]}</FieldError>
                        </Field>
                    ))}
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
