<script lang="ts">
    import type { StatsOverview } from '@halogenhq/core';
    import { StatsCard } from '@/components/widgets/widget-frame';
    import StatGrid from './stats-overview/stat-grid.svelte';
    import WidgetEmptyStateView from './stats-overview/widget-empty-state-view.svelte';

    // One card, whose rules part its figures. An overview without figures shows its empty state, or nothing. A stat's range
    // travels under the widget's name, as `audience-overview[range]=7d`, so a screen's overview, which reloads nothing,
    // offers no picker.
    let {
        name,
        prop,
        heading,
        headingAs,
        description,
        data,
    }: {
        data: StatsOverview;
        name?: string;
        prop?: string;
        heading?: string | null;
        headingAs?: 'h2' | 'h5';
        description?: string | null;
    } = $props();

    const header = $derived({ heading, headingAs, description });
    const reload = $derived(name && prop ? { name, prop } : undefined);
</script>

{#if data.stats.length > 0}
    <StatsCard {...header}><StatGrid stats={data.stats} {reload} isHeaded={!!heading} /></StatsCard>
{:else if data.emptyState}
    <StatsCard {...header}>
        <div class="py-4"><WidgetEmptyStateView state={data.emptyState} /></div>
    </StatsCard>
{/if}
