import { Link, usePage } from '@inertiajs/react';
import { PencilIcon } from 'lucide-react';
import { FormRenderer } from '@/components/form-renderer';
import { Button } from '@/components/ui/button';
import { useFormStore } from '@/lib/form-store';
import { recordTitle, recordUrl } from '@/lib/record';
import type { LayoutProps, Resource, ResourceRecord, SharedData } from '@/types';

type Props = {
    resource: Resource;
    record: ResourceRecord;
    optionLabels: Record<string, string>;
    can: { update: boolean; delete: boolean };
};

/** The record's form, read-only: every field shows its value, disabled, and nothing submits. */
export default function View({ resource, record, optionLabels }: Props) {
    const { panel } = usePage().props;
    const store = useFormStore(resource.form.components, 'view', record);
    return (
        <div className="max-w-2xl rounded-lg border bg-card p-6">
            <FormRenderer
                store={store}
                resourceUrl={`${panel.path}/${resource.slug}`}
                optionLabels={optionLabels}
                columns={resource.form.columns}
            />
        </div>
    );
}

View.layout = ({ resource, record, can, panel }: Props & SharedData): LayoutProps => {
    const name = recordTitle(resource, record);
    const base = `${panel.path}/${resource.slug}`;
    return {
        title: `View ${name}`,
        breadcrumbs: [{ title: resource.navigationLabel, href: base }, { title: name }, { title: 'View' }],
        actions: can.update && (
            <Button variant="outline" render={<Link href={`${recordUrl(base, resource, record)}/edit`} />}>
                <PencilIcon />
                Edit
            </Button>
        ),
    };
};
