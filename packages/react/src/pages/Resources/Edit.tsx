import { ResourceForm } from '@/components/resource-form';
import type { LayoutProps, Resource, ResourceRecord, SharedData } from '@/types';

type Props = { resource: Resource; record: ResourceRecord };

export default function Edit({ resource, record }: Props) {
    return <ResourceForm resource={resource} record={record} />;
}

Edit.layout = ({ resource, record, panel }: Props & SharedData): LayoutProps => {
    const name = String(record[resource.recordTitleAttribute ?? resource.recordRouteKeyName] ?? '');
    return {
        title: `Edit ${name}`,
        breadcrumbs: [
            { title: resource.navigationLabel, href: `${panel.path}/${resource.slug}` },
            { title: name },
            { title: 'Edit' },
        ],
    };
};
