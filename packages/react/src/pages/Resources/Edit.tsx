import { ResourceForm } from '@/components/resource-form';
import type { LayoutProps, Resource, ResourceRecord, SharedData } from '@/types';

type Props = {
    resource: Resource;
    record: ResourceRecord;
    optionLabels: Record<string, string>;
    can: { delete: boolean };
};

export default function Edit({ resource, record, optionLabels }: Props) {
    return <ResourceForm resource={resource} record={record} optionLabels={optionLabels} />;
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
