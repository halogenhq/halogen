import { ResourceForm } from '@/components/resource-form';
import { translator } from '@/lib/i18n';
import type { LayoutProps, Resource, SharedData } from '@/types';

type Props = { resource: Resource };

export default function Create({ resource }: Props) {
    return <ResourceForm resource={resource} />;
}

Create.layout = (props: Props & SharedData): LayoutProps => {
    const { resource, panel } = props;
    const t = translator(props);
    return {
        // Title case, as Filament's `getTitleCaseModelLabel`: "Create Blog Post".
        title: t('resources.pages.create.title', {
            label: resource.modelLabel.replace(/(^|\s)\S/g, (letter) => letter.toUpperCase()),
        }),
        breadcrumbs: [
            { title: resource.navigationLabel, href: `${panel.path}/${resource.slug}` },
            { title: t('resources.pages.create.breadcrumb') },
        ],
    };
};
