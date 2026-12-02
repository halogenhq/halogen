import { ResourceForm } from '@/components/resource-form';
import type { LayoutProps, Resource, SharedData } from '@/types';

type Props = { resource: Resource };

export default function Create({ resource }: Props) {
    return <ResourceForm resource={resource} />;
}

Create.layout = ({ resource, panel }: Props & SharedData): LayoutProps => ({
    // Title case, as Filament's `getTitleCaseModelLabel`: "Create Blog Post".
    title: `Create ${resource.modelLabel.replace(/(^|\s)\S/g, (letter) => letter.toUpperCase())}`,
    breadcrumbs: [{ title: resource.navigationLabel, href: `${panel.path}/${resource.slug}` }, { title: 'Create' }],
});
