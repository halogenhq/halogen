<script module lang="ts">
    import {
        breadcrumbItems,
        translator,
        type ResourcesCreateProps,
        type SharedProps,
        type WithOnceProps,
    } from '@halogenhq/core';
    import { withHeading } from '@halogenhq/core/heading';
    import { formPageWidth } from '@halogenhq/core/page-cards';
    import CreateActions from '@/components/create-actions.svelte';
    import AppLayout from '@/layouts/app-layout.svelte';
    import type { PageLayout } from '@/types';

    type Props = WithOnceProps<ResourcesCreateProps, 'resource'>;

    export const layout = (props: Props & SharedProps): PageLayout => {
        const { resource, panel } = props;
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
                    actions,
                },
                props.heading,
            ),
        ];
    };
</script>

<script lang="ts">
    import { ResourceForm } from '@/components/form/resource-form';
    import SubNavigation from '@/components/sub-navigation.svelte';

    let { resource, optionLabels, formActions, subNavigation }: Props = $props();
</script>

{#snippet actions()}<CreateActions />{/snippet}

<SubNavigation items={subNavigation}><ResourceForm {resource} {optionLabels} {formActions} /></SubNavigation>
