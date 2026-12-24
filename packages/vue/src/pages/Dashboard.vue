<script lang="ts">
import { lazyPart } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

const PageHeaderActions = lazyPart(chunks.headerActions);
const DashboardFilters = lazyPart(chunks.dashboardFilters);
const DashboardFilterTrigger = lazyPart(chunks.dashboardFilterTrigger);
</script>

<script setup lang="ts">
import { breadcrumbItems, translator, type DashboardProps, type FormValues, type SharedProps } from '@halogenhq/core';
import { h } from 'vue';
import NavigationCards from '@/components/navigation-cards.vue';
import SubNavigation from '@/components/sub-navigation.vue';
import { DashboardFiltersLoading, DashboardFilterTriggerLoading } from '@/components/widgets/dashboard-filters-loading';
import { Widgets } from '@/components/widgets/widget';
import AppLayout from '@/layouts/app-layout.vue';
import { suspended } from '@/lib/suspended';
import { useRememberedFilters } from '@/lib/use-remembered-filters';
import type { PageLayout } from '@/types';

type Props = DashboardProps;

// The panel's home page without a dashboard shows an item for each page of its navigation instead.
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
                ? () =>
                      suspended(
                          () => h(DashboardFilterTrigger, filters),
                          () => h(DashboardFilterTriggerLoading, { values: filters.values }),
                          dashboard.url,
                      )
                : undefined;
        // The Filters button joins the toolbar as the page's own control, so that the toolbar is the header's and
        // measures the room the header gives it.
        const headerActions = dashboard?.headerActions;
        return [
            AppLayout,
            {
                title: dashboard?.title ?? translator(props)('pages.dashboard.title'),
                breadcrumbs: breadcrumbItems(props.breadcrumbs),
                actions: headerActions?.length
                    ? suspended(() =>
                          h(
                              PageHeaderActions,
                              { actions: headerActions, states: props.actionStates ?? {} },
                              trigger && { controls: trigger },
                          ),
                      )
                    : trigger?.(),
                headerFilters:
                    filters && !dashboard.filtersInModal
                        ? suspended(
                              () => h(DashboardFilters, filters),
                              () => h(DashboardFiltersLoading, { filters: form, values: filters.values }),
                              dashboard.url,
                          )
                        : undefined,
            },
        ];
    },
});
const { dashboard, filterErrors, subNavigation } = defineProps<Props>();
useRememberedFilters(() => ({ dashboard, filterErrors }));
</script>

<template>
    <SubNavigation v-if="dashboard" :items="subNavigation">
        <Widgets :widgets="dashboard.widgets" :columns="dashboard.columns" />
    </SubNavigation>
    <NavigationCards v-else />
</template>
