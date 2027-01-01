<script module lang="ts">
    import { breadcrumbItems, translator, type DashboardProps, type SharedProps } from '@halogenhq/core';
    import DashboardActions from '@/components/dashboard/dashboard-actions.svelte';
    import DashboardHeaderFilters from '@/components/dashboard/dashboard-header-filters.svelte';
    import { canCustomize } from '@/components/dashboard/filters';
    import AppLayout from '@/layouts/app-layout.svelte';
    import { lazyPart } from '@/lib/lazy';
    import { chunks } from '@/lib/page-chunks';
    import type { PageLayout } from '@/types';

    export const layout = (props: DashboardProps & SharedProps): PageLayout => {
        const { dashboard } = props;
        const inModal = !!dashboard?.filters && !!dashboard.filtersInModal;
        return [
            AppLayout,
            {
                title: dashboard?.title ?? translator(props)('pages.dashboard.title'),
                isWide: true,
                breadcrumbs: breadcrumbItems(props.breadcrumbs),
                actions: dashboard?.headerActions?.length || inModal || canCustomize(props) ? actions : undefined,
                headerFilters: dashboard?.filters && !inModal ? headerFilters : undefined,
            },
        ];
    };

    const CustomizedWidgets = lazyPart(chunks.customizedWidgets, 'CustomizedWidgets');
</script>

<script lang="ts">
    import Home from '@/components/home/home.svelte';
    import SubNavigation from '@/components/sub-navigation.svelte';
    import Suspense from '@/components/suspense.svelte';
    import { NoWidgets } from '@/components/widgets/dashboard-layout';
    import { Widgets } from '@/components/widgets/widget';
    import { useEndCustomizing, useIsCustomizing } from '@/lib/use-customizing.svelte';
    import { useRememberedFilters } from '@/lib/use-remembered-filters.svelte';

    let { dashboard, filterErrors, guide, hiddenResources, subNavigation }: DashboardProps = $props();
    useRememberedFilters(() => ({ dashboard, filterErrors }));
    useEndCustomizing(() => dashboard?.url);
    const customizing = useIsCustomizing(() => dashboard?.url);
</script>

{#snippet actions()}<DashboardActions />{/snippet}
{#snippet headerFilters()}<DashboardHeaderFilters />{/snippet}

{#if dashboard}
    <SubNavigation items={subNavigation}>
        {#if customizing.current && dashboard.layout}
            <Suspense>
                <CustomizedWidgets {dashboard} />
                {#snippet fallback()}<Widgets widgets={dashboard.widgets} columns={dashboard.columns} />{/snippet}
            </Suspense>
        {:else if dashboard.widgets.length === 0 && dashboard.layout?.hidden.length}
            <NoWidgets />
        {:else}
            <Widgets widgets={dashboard.widgets} columns={dashboard.columns} />
        {/if}
    </SubNavigation>
{:else}
    <Home {guide} {hiddenResources} />
{/if}
