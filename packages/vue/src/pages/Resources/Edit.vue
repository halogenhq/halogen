<script lang="ts">
import { lazyPart } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

const RelationManagers = lazyPart(chunks.relationManagers);
</script>

<script setup lang="ts">
import {
    breadcrumbItems,
    recordTitle,
    recordUrl,
    translator,
    type ResourcesEditProps,
    type SharedProps,
    type WithOnceProps,
} from '@halogenhq/core';
import { withHeading } from '@halogenhq/core/heading';
import { formPageWidth } from '@halogenhq/core/page-cards';
import { computed, h } from 'vue';
import FileProps from '@/components/files/file-props.vue';
import { FORM_FILES } from '@/components/files/file-refresh';
import { ResourceForm } from '@/components/form/resource-form';
import TableSkeleton from '@/components/relation-managers/manager-skeleton.vue';
import { RenderHook } from '@/components/render-hook';
import SubNavigation from '@/components/sub-navigation.vue';
import PartSuspense from '@/components/suspense.vue';
import { Widgets } from '@/components/widgets/widget';
import AppLayout from '@/layouts/app-layout.vue';
import { cn } from '@/lib/cn';
import { formWidth } from '@/lib/form-width';
import { useTranslator } from '@/lib/i18n';
import { recordHeader } from '@/lib/record-header';
import type { PageLayout } from '@/types';

type Props = WithOnceProps<ResourcesEditProps, 'resource'>;

defineOptions({
    layout: (props: Props & SharedProps): PageLayout => {
        const { resource, record, panel, canView } = props;
        const t = translator(props);
        const name = recordTitle(resource, record);
        const list = `${panel.path}/${resource.slug}`;
        return [
            AppLayout,
            withHeading(
                {
                    title: t('resources.pages.edit.title', { title: name }),
                    // The breadcrumb and the tab say that it is the edit page.
                    heading: name,
                    maxContentWidth: resource.maxContentWidth,
                    formWidth: formPageWidth(resource.form, 'edit', [
                        props.relationManagers,
                        props.headerWidgets,
                        props.footerWidgets,
                        props.subNavigation,
                    ]),
                    breadcrumbs: [
                        ...breadcrumbItems(resource.breadcrumbs),
                        { title: resource.navigationLabel, href: list },
                        { title: name, href: canView ? recordUrl(list, resource, record) : undefined },
                        { title: t('resources.pages.edit.breadcrumb') },
                    ],
                    actions: recordHeader({ ...props, page: 'edit' }),
                },
                props.heading,
            ),
        ];
    },
});
const {
    resource,
    record,
    optionLabels,
    fileUrls,
    downloadUrls,
    fileDetails,
    entryUrls,
    formActions,
    relationManagers,
    relationManagersCombined,
    headerWidgets,
    footerWidgets,
    subNavigation,
} = defineProps<Props>();
const t = useTranslator();
// The managers' tabs follow the form's own tab when the resource combines them.
const combined = computed(() => relationManagersCombined === true && relationManagers.length > 0);

const RecordForm = () =>
    h(FileProps, { value: FORM_FILES }, () =>
        h(ResourceForm, {
            resource,
            record,
            optionLabels,
            fileUrls,
            downloadUrls,
            fileDetails,
            entryUrls,
            formActions,
        }),
    );
</script>

<template>
    <SubNavigation :items="subNavigation">
        <!-- One column, the form's and its managers', whose edges they share. -->
        <div :class="cn('flex flex-col gap-3 sm:gap-5', formWidth(resource.form))">
            <RenderHook hook="pageHeaderWidgetsBefore" />
            <Widgets :widgets="headerWidgets" />
            <RenderHook hook="pageHeaderWidgetsAfter" />
            <RecordForm v-if="!combined" />
            <template v-if="relationManagers.length > 0">
                <RenderHook hook="relationManagerBefore" />
                <!-- Until the tabs' code arrives, a combined page shows its own tab alone, and another the first
                    relation's table loading in its place. -->
                <PartSuspense>
                    <RelationManagers
                        :tabs="relationManagers"
                        :resource="resource"
                        :record="record"
                        :content-label="t('actions.edit')"
                    >
                        <template v-if="combined" #content><RecordForm /></template>
                    </RelationManagers>
                    <template #fallback>
                        <RecordForm v-if="combined" />
                        <TableSkeleton v-else :label="relationManagers[0]!.label" />
                    </template>
                </PartSuspense>
                <RenderHook hook="relationManagerAfter" />
            </template>
            <RenderHook hook="pageFooterWidgetsBefore" />
            <Widgets :widgets="footerWidgets" />
            <RenderHook hook="pageFooterWidgetsAfter" />
        </div>
    </SubNavigation>
</template>
