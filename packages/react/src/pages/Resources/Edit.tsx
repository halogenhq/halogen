import { usePage } from '@inertiajs/react';
import { ResourceForm } from '@/components/resource-form';
import AppLayout from '@/layouts/app-layout';
import type { Resource, ResourceRecord } from '@/types';

type Props = { resource: Resource; record: ResourceRecord; optionLabels: Record<string, string> };

export default function Edit({ resource, record, optionLabels }: Props) {
    const { panel } = usePage().props;
    const name = String(record[resource.recordTitleAttribute ?? resource.recordRouteKeyName] ?? '');

    return (
        <AppLayout
            title={`Edit ${name}`}
            breadcrumbs={[
                { title: resource.navigationLabel, href: `${panel.path}/${resource.slug}` },
                { title: name },
                { title: 'Edit' },
            ]}
        >
            <ResourceForm resource={resource} record={record} optionLabels={optionLabels} />
        </AppLayout>
    );
}
