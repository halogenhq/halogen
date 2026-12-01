import { usePage } from '@inertiajs/react';
import { ResourceForm } from '@/components/resource-form';
import AppLayout from '@/layouts/app-layout';
import type { Resource } from '@/types';

export default function Create({ resource }: { resource: Resource }) {
    const { panel } = usePage().props;
    const title = `Create ${resource.modelLabel}`;

    return (
        <AppLayout
            title={title}
            breadcrumbs={[
                { title: resource.navigationLabel, href: `${panel.path}/${resource.slug}` },
                { title: 'Create' },
            ]}
        >
            <ResourceForm resource={resource} />
        </AppLayout>
    );
}
