<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';
    import { chunks } from '@/lib/page-chunks';

    const PageHeaderActions = lazyPart(chunks.headerActions, 'PageHeaderActions');
</script>

<script lang="ts">
    import type { DashboardProps } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import Suspense from '@/components/suspense.svelte';
    import DashboardFilterTrigger from '@/components/widgets/dashboard-filter-trigger.svelte';
    import { CustomizeDashboard } from '@/components/widgets/dashboard-layout';
    import { canCustomize, dashboardFilters } from './filters';

    // The Filters and Customize buttons join the toolbar as the page's own controls, so that the toolbar is the header's
    // and measures the room the header gives it.
    const page = usePage<DashboardProps>();
    const dashboard = $derived(page.props.dashboard);
    const filters = $derived(dashboard?.filtersInModal ? dashboardFilters(page.props) : undefined);
    const customizes = $derived(canCustomize(page.props));
</script>

{#snippet controls()}
    {#if filters}
        {#key filters.dashboard.url}
            <DashboardFilterTrigger {...filters} />
        {/key}
    {/if}
    {#if dashboard && customizes}
        {#key dashboard.url}
            <CustomizeDashboard {dashboard} />
        {/key}
    {/if}
{/snippet}

{#if dashboard?.headerActions?.length}
    <Suspense>
        <PageHeaderActions
            actions={dashboard.headerActions}
            states={page.props.actionStates ?? {}}
            controls={filters || customizes ? controls : undefined}
        />
    </Suspense>
{:else}
    {@render controls()}
{/if}
