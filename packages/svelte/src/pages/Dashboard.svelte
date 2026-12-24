<script module lang="ts">
    import { breadcrumbItems, translator, type DashboardProps, type SharedProps } from '@halogenhq/core';
    import DashboardActions from '@/components/dashboard/dashboard-actions.svelte';
    import DashboardHeaderFilters from '@/components/dashboard/dashboard-header-filters.svelte';
    import AppLayout from '@/layouts/app-layout.svelte';
    import type { PageLayout } from '@/types';

    export const layout = (props: DashboardProps & SharedProps): PageLayout => {
        const { dashboard } = props;
        const inModal = !!dashboard?.filters && !!dashboard.filtersInModal;
        return [
            AppLayout,
            {
                title: dashboard?.title ?? translator(props)('pages.dashboard.title'),
                breadcrumbs: breadcrumbItems(props.breadcrumbs),
                actions: dashboard?.headerActions?.length || inModal ? actions : undefined,
                headerFilters: dashboard?.filters && !inModal ? headerFilters : undefined,
            },
        ];
    };
</script>

<script lang="ts">
    import NavigationCards from '@/components/navigation-cards.svelte';
    import SubNavigation from '@/components/sub-navigation.svelte';
    import { Widgets } from '@/components/widgets/widget';
    import { useRememberedFilters } from '@/lib/use-remembered-filters.svelte';

    // The panel's home page without a dashboard shows an item for each page of its navigation instead.
    let { dashboard, filterErrors, subNavigation }: DashboardProps = $props();
    useRememberedFilters(() => ({ dashboard, filterErrors }));
</script>

{#snippet actions()}<DashboardActions />{/snippet}
{#snippet headerFilters()}<DashboardHeaderFilters />{/snippet}

{#if dashboard}
    <SubNavigation items={subNavigation}>
        <Widgets widgets={dashboard.widgets} columns={dashboard.columns} />
    </SubNavigation>
{:else}
    <NavigationCards />
{/if}
