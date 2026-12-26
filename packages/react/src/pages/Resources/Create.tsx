import {
    breadcrumbItems,
    translator,
    type SharedProps,
    type ResourcesCreateProps,
    type WithOnceProps,
} from '@halogenhq/core';
import { withHeading } from '@halogenhq/core/heading';
import { formPageWidth } from '@halogenhq/core/page-cards';
import { ResourceHeaderActions } from '@/components/actions/header-actions';
import { ResourceForm } from '@/components/form/resource-form';
import { SubNavigation } from '@/components/sub-navigation';
import AppLayout from '@/layouts/app-layout';
import type { PageLayout } from '@/types';

type Props = WithOnceProps<ResourcesCreateProps, 'resource'>;

export default function Create({ resource, optionLabels, formActions, subNavigation }: Props) {
    return (
        <SubNavigation items={subNavigation}>
            <ResourceForm resource={resource} optionLabels={optionLabels} formActions={formActions} />
        </SubNavigation>
    );
}

Create.layout = (props: Props & SharedProps): PageLayout => {
    const { resource, panel, headerActions, actionStates } = props;
    const t = translator(props);
    return [
        AppLayout,
        withHeading(
            {
                // The label as the resource words it: a title-cased "Tạo Bài Viết" reads wrong in most languages.
                title: t('resources.pages.create.title', { label: resource.modelLabel }),
                breadcrumbs: [
                    ...breadcrumbItems(resource.breadcrumbs),
                    { title: resource.navigationLabel, href: `${panel.path}/${resource.slug}` },
                    { title: t('resources.pages.create.breadcrumb') },
                ],
                maxContentWidth: resource.maxContentWidth,
                formWidth: formPageWidth(resource.form, 'create', [props.subNavigation]),
                actions: (
                    <ResourceHeaderActions
                        resource={resource}
                        actions={headerActions}
                        states={actionStates}
                        deepLinks
                        choice="outlined"
                    />
                ),
            },
            props.heading,
        ),
    ];
};
