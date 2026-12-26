<script lang="ts">
    import type { DashboardProps } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import DashboardFilters from '@/components/widgets/dashboard-filters.svelte';
    import { dashboardFilters } from './filters';

    const page = usePage<DashboardProps>();
    const filters = $derived(dashboardFilters(page.props));
</script>

{#if filters}
    {#key filters.dashboard.url}
        <DashboardFilters {...filters} />
    {/key}
{/if}
