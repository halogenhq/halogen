<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';
    import { chunks } from '@/lib/page-chunks';

    const PageHeaderActions = lazyPart(chunks.headerActions, 'PageHeaderActions');
    const DashboardFilterTrigger = lazyPart(chunks.dashboardFilterTrigger, 'DashboardFilterTrigger');
</script>

<script lang="ts">
    import type { DashboardProps } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import Suspense from '@/components/suspense.svelte';
    import { DashboardFilterTriggerLoading } from '@/components/widgets/dashboard-filters-loading';
    import { dashboardFilters } from './filters';

    // The Filters button joins the toolbar as the page's own control, so that the toolbar is the header's and measures
    // the room the header gives it.
    const page = usePage<DashboardProps>();
    const dashboard = $derived(page.props.dashboard);
    const filters = $derived(dashboard?.filtersInModal ? dashboardFilters(page.props) : undefined);
</script>

{#snippet trigger()}
    {#if filters}
        {#key filters.dashboard.url}
            <Suspense>
                {#snippet fallback()}<DashboardFilterTriggerLoading values={filters.values} />{/snippet}
                <DashboardFilterTrigger {...filters} />
            </Suspense>
        {/key}
    {/if}
{/snippet}

{#if dashboard?.headerActions?.length}
    <Suspense>
        <PageHeaderActions
            actions={dashboard.headerActions}
            states={page.props.actionStates ?? {}}
            controls={filters ? trigger : undefined}
        />
    </Suspense>
{:else}
    {@render trigger()}
{/if}
