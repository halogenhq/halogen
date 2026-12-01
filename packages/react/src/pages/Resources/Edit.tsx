import { usePage } from '@inertiajs/react';
import { ResourceForm } from '@/components/resource-form';
import AppLayout from '@/layouts/app-layout';
import type { Resource, ResourceRecord } from '@/types';

export default function Edit({ resource, record }: { resource: Resource; record: ResourceRecord }) {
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
            <ResourceForm resource={resource} record={record} />
        </AppLayout>
    );
}
