import { ResourceForm } from '@/components/resource-form';
import { translator } from '@/lib/i18n';
import { recordTitle } from '@/lib/record';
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

Edit.layout = (props: Props & SharedData): LayoutProps => {
    const { resource, record, panel } = props;
    const t = translator(props);
    const name = recordTitle(resource, record);
    return {
        title: t('resources.pages.edit.title', { title: name }),
        breadcrumbs: [
            { title: resource.navigationLabel, href: `${panel.path}/${resource.slug}` },
            { title: name },
            { title: t('resources.pages.edit.breadcrumb') },
        ],
    };
};
