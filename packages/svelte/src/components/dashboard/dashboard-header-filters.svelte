<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';
    import { chunks } from '@/lib/page-chunks';

    const DashboardFilters = lazyPart(chunks.dashboardFilters, 'DashboardFilters');
</script>

<script lang="ts">
    import type { DashboardProps } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import Suspense from '@/components/suspense.svelte';
    import { DashboardFiltersLoading } from '@/components/widgets/dashboard-filters-loading';
    import { dashboardFilters } from './filters';

    const page = usePage<DashboardProps>();
    const filters = $derived(dashboardFilters(page.props));
</script>

{#if filters}
    {#key filters.dashboard.url}
        <Suspense>
            {#snippet fallback()}
                <DashboardFiltersLoading filters={filters.dashboard.filters!} values={filters.values} />
            {/snippet}
            <DashboardFilters {...filters} />
        </Suspense>
    {/key}
{/if}
