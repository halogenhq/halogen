<script lang="ts">
import { lazyPart } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

const PageHeaderActions = lazyPart(chunks.headerActions);
const CustomizedWidgets = lazyPart(chunks.customizedWidgets);
</script>

<script setup lang="ts">
import { breadcrumbItems, translator, type DashboardProps, type FormValues, type SharedProps } from '@halogenhq/core';
import { Fragment, h } from 'vue';
import { Home } from '@/components/home';
import SubNavigation from '@/components/sub-navigation.vue';
import PartSuspense from '@/components/suspense.vue';
import DashboardFilterTrigger from '@/components/widgets/dashboard-filters/dashboard-filter-trigger.vue';
import DashboardFilters from '@/components/widgets/dashboard-filters/dashboard-filters.vue';
import { CustomizeDashboard, NoWidgets } from '@/components/widgets/dashboard-layout';
import { Widgets } from '@/components/widgets/widget';
import AppLayout from '@/layouts/app-layout.vue';
import { suspended } from '@/lib/suspended';
import { useEndCustomizing, useIsCustomizing } from '@/lib/use-customizing';
import { useRememberedFilters } from '@/lib/use-remembered-filters';
import type { PageLayout } from '@/types';

type Props = DashboardProps;

defineOptions({
    layout: (props: Props & SharedProps): PageLayout => {
        const { dashboard } = props;
        const form = dashboard?.filters;
        const filters = form && {
            dashboard,
            values: (props.filters ?? {}) as FormValues,
            errors: props.filterErrors ?? {},
            optionLabels: props.optionLabels ?? undefined,
        };
        const trigger =
            filters && dashboard.filtersInModal
                ? () => h(DashboardFilterTrigger, { key: dashboard.url, ...filters })
                : undefined;
        const isEmpty = !dashboard?.widgets.length && !dashboard?.layout?.hidden.length;
        const customize =
            dashboard?.layout && !isEmpty ? () => h(CustomizeDashboard, { key: dashboard.url, dashboard }) : undefined;
        // They join the toolbar as the page's own controls, so that the toolbar is the header's and measures the room
        // the header gives it.
        const controls =
            trigger || customize
                ? () =>
                      h(
                          Fragment,
                          [trigger?.(), customize?.()].filter((part) => !!part),
                      )
                : undefined;
        const headerActions = dashboard?.headerActions;
        return [
            AppLayout,
            {
                title: dashboard?.title ?? translator(props)('pages.dashboard.title'),
                isWide: true,
                breadcrumbs: breadcrumbItems(props.breadcrumbs),
                actions: headerActions?.length
                    ? suspended(() =>
                          h(
                              PageHeaderActions,
                              { actions: headerActions, states: props.actionStates ?? {} },
                              controls && { controls },
                          ),
                      )
                    : controls?.(),
                headerFilters:
                    filters && !dashboard.filtersInModal
                        ? h(DashboardFilters, { key: dashboard.url, ...filters })
                        : undefined,
            },
        ];
    },
});
const { dashboard, filterErrors, guide, hiddenResources, subNavigation } = defineProps<Props>();
useRememberedFilters(() => ({ dashboard, filterErrors }));
useEndCustomizing(() => dashboard?.url);
const customizing = useIsCustomizing(() => dashboard?.url);
</script>

<template>
    <SubNavigation v-if="dashboard" :items="subNavigation">
        <PartSuspense v-if="customizing && dashboard.layout">
            <CustomizedWidgets :dashboard="dashboard" />
            <template #fallback><Widgets :widgets="dashboard.widgets" :columns="dashboard.columns" /></template>
        </PartSuspense>
        <NoWidgets v-else-if="dashboard.widgets.length === 0 && dashboard.layout?.hidden.length" />
        <Widgets v-else :widgets="dashboard.widgets" :columns="dashboard.columns" />
    </SubNavigation>
    <Home v-else :guide="guide" :hidden-resources="hiddenResources" />
</template>
