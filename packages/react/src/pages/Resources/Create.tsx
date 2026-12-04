import { ResourceForm } from '@/components/resource-form';
import { translator } from '@/lib/i18n';
import type { LayoutProps, OptionLabels, Resource, SharedData } from '@/types';

/** The resource, and the labels of the records that its relationship selects start with for the user. */
type Props = { resource: Resource; optionLabels: OptionLabels };

export default function Create({ resource, optionLabels }: Props) {
    return <ResourceForm resource={resource} optionLabels={optionLabels} />;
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
        maxContentWidth: resource.maxContentWidth,
    };
};
