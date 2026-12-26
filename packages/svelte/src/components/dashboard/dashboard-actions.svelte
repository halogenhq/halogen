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
            <DashboardFilterTrigger {...filters} />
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
