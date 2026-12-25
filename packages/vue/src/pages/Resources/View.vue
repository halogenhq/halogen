<script setup lang="ts">
import {
    breadcrumbItems,
    recordTitle,
    translator,
    type ResourcesViewProps,
    type SharedProps,
    type WithOnceProps,
} from '@halogenhq/core';
import { withHeading } from '@halogenhq/core/heading';
import { formPageWidth } from '@halogenhq/core/page-cards';
import { computed, h } from 'vue';
import { preload } from '@/components/form/form-chunks';
import RecordView from '@/components/record-view.vue';
import RecordActivity from '@/components/record/record-activity.vue';
import RecordManagers from '@/components/record/record-managers.vue';
import { RenderHook } from '@/components/render-hook';
import SubNavigation from '@/components/sub-navigation.vue';
import { Widgets } from '@/components/widgets/widget';
import AppLayout from '@/layouts/app-layout.vue';
import { cn } from '@/lib/cn';
import { formWidth } from '@/lib/form-width';
import { recordHeader } from '@/lib/record-header';
import type { PageLayout } from '@/types';

type Props = WithOnceProps<ResourcesViewProps, 'resource'>;

// A lazy section of the infolist loads its entries into `lazyEntries` once it shows, and the record's timeline into
// `activity` as its section scrolls into view. An admin whom the resource's policy lets revoke it sees the AI access of
// the user whom the record is.
defineOptions({
    layout: (props: Props & SharedProps): PageLayout => {
        const { resource, record, panel } = props;
        const t = translator(props);
        const name = recordTitle(resource, record);
        return [
            AppLayout,
            withHeading(
                {
                    title: name,
                    maxContentWidth: resource.maxContentWidth,
                    formWidth: formPageWidth(resource.form, 'view', [
                        resource.infolist,
                        props.relationManagers,
                        props.headerWidgets,
                        props.footerWidgets,
                        props.subNavigation,
                        props.hasActivity,
                        props.aiAccess,
                    ]),
                    breadcrumbs: [
                        ...breadcrumbItems(resource.breadcrumbs),
                        { title: resource.navigationLabel, href: `${panel.path}/${resource.slug}` },
                        { title: name },
                        { title: t('resources.pages.view.breadcrumb') },
                    ],
                    actions: recordHeader({ ...props, page: 'view' }),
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
    lazyEntries,
    relationManagers,
    relationManagersCombined,
    headerWidgets,
    footerWidgets,
    subNavigation,
    hasActivity,
    activityUrl,
    aiAccess,
} = defineProps<Props>();
const code: Promise<unknown> = preload((resource.infolist ?? resource.form).components, 'view');
// The managers' tabs follow the record's own tab when the resource combines them.
const combined = computed(() => relationManagersCombined === true && relationManagers.length > 0);

const Managers = (_: object, { slots }: { slots: { content?: () => unknown } }) =>
    h(RecordManagers, { tabs: relationManagers, resource, record }, slots);
const Activity = () => h(RecordActivity, { aiAccess, hasActivity, activityUrl, code });
const Record = (_: object, { slots }: { slots: { after?: () => unknown } }) =>
    h(
        RecordView,
        {
            resource,
            record,
            optionLabels: optionLabels ?? undefined,
            fileUrls: fileUrls ?? undefined,
            downloadUrls: downloadUrls ?? undefined,
            fileDetails,
            entryUrls,
            lazyEntries: lazyEntries ?? undefined,
        },
        slots,
    );
</script>

<template>
    <SubNavigation :items="subNavigation">
        <!-- One column, the record's and its managers', whose edges they share: the content width, or a read-only form's
            own. -->
        <div :class="cn('flex flex-col gap-3 sm:gap-5', !resource.infolist && formWidth(resource.form))">
            <RenderHook hook="pageHeaderWidgetsBefore" />
            <Widgets :widgets="headerWidgets" />
            <RenderHook hook="pageHeaderWidgetsAfter" />
            <template v-if="combined">
                <Managers>
                    <template #content><Record /></template>
                </Managers>
                <Activity />
            </template>
            <Record v-else>
                <template #after>
                    <Managers />
                    <Activity />
                </template>
            </Record>
            <RenderHook hook="pageFooterWidgetsBefore" />
            <Widgets :widgets="footerWidgets" />
            <RenderHook hook="pageFooterWidgetsAfter" />
        </div>
    </SubNavigation>
</template>
