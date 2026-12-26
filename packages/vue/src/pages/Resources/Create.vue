<script setup lang="ts">
import {
    breadcrumbItems,
    translator,
    type ResourcesCreateProps,
    type SharedProps,
    type WithOnceProps,
} from '@halogenhq/core';
import { withHeading } from '@halogenhq/core/heading';
import { formPageWidth } from '@halogenhq/core/page-cards';
import { h } from 'vue';
import { ResourceHeaderActions } from '@/components/actions/header-actions';
import { ResourceForm } from '@/components/form/resource-form';
import SubNavigation from '@/components/sub-navigation.vue';
import AppLayout from '@/layouts/app-layout.vue';
import type { PageLayout } from '@/types';

type Props = WithOnceProps<ResourcesCreateProps, 'resource'>;

defineOptions({
    layout: (props: Props & SharedProps): PageLayout => {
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
                    actions: h(ResourceHeaderActions, {
                        resource,
                        actions: headerActions,
                        states: actionStates,
                        deepLinks: true,
                        choice: 'outlined',
                    }),
                },
                props.heading,
            ),
        ];
    },
});
const { resource, optionLabels, formActions, subNavigation } = defineProps<Props>();
</script>

<template>
    <SubNavigation :items="subNavigation">
        <ResourceForm :resource="resource" :option-labels="optionLabels" :form-actions="formActions" />
    </SubNavigation>
</template>
