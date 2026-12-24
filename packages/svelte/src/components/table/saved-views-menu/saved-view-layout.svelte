<script lang="ts">
    import type { SavedViews, TableLayout } from '@halogenhq/core';
    import { activeView } from '@halogenhq/core/table';
    import { onMount } from 'svelte';

    // Lays the table out as the user's default view does when a visit without a query opens the list with it.
    let { views, url, onLayout }: { views: SavedViews; url: string; onLayout: (layout: TableLayout) => void } =
        $props();
    onMount(() => {
        const active = activeView(views.views, url);
        if (active?.isDefault && active.isOwn && active.state.layout) onLayout(active.state.layout);
    });
</script>
