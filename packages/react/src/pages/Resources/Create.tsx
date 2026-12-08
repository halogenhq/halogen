import { breadcrumbItems, translator, type SharedProps, type ResourcesCreateProps } from '@halogenhq/core';
import { withHeading } from '@halogenhq/core/heading';
import { ResourceHeaderActions } from '@/components/actions/header-actions';
import { ResourceForm } from '@/components/resource-form';
import { SubNavigation } from '@/components/sub-navigation';
import type { LayoutProps } from '@/types';

type Props = ResourcesCreateProps;

export default function Create({ resource, optionLabels, formActions, subNavigation }: Props) {
    return (
        <SubNavigation items={subNavigation}>
            <ResourceForm resource={resource} optionLabels={optionLabels} formActions={formActions} />
        </SubNavigation>
    );
}

Create.layout = (props: Props & SharedProps): LayoutProps => {
    const { resource, panel, headerActions, actionStates } = props;
    const t = translator(props);
    return withHeading(
        {
            // Title case, as Filament's `getTitleCaseModelLabel`: "Create Blog Post".
            title: t('resources.pages.create.title', {
                label: resource.modelLabel.replace(/(^|\s)\S/g, (letter) => letter.toUpperCase()),
            }),
            breadcrumbs: [
                ...breadcrumbItems(resource.breadcrumbs),
                { title: resource.navigationLabel, href: `${panel.path}/${resource.slug}` },
                { title: t('resources.pages.create.breadcrumb') },
            ],
            maxContentWidth: resource.maxContentWidth,
            actions: (
                <ResourceHeaderActions
                    resource={resource}
                    actions={headerActions}
                    states={actionStates}
                    choice="none"
                />
            ),
        },
        props.heading,
    );
};
