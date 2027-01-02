<script lang="ts">
    import type { EmptyState as EmptyStateComponent } from '@halogenhq/core';
    import Icon from '@/components/icon.svelte';
    import EmptyState from '@/components/patterns/empty-state.svelte';

    let { component }: { component: EmptyStateComponent } = $props();
</script>

{#snippet icon()}
    {#if component.icon}<Icon name={component.icon} />{/if}
{/snippet}

<!-- Dashed, since the form's own content surrounds the place that it holds. A heading of the page or of its section
names the place. -->
<EmptyState
    icon={component.icon ? icon : undefined}
    title={component.heading}
    titleAs="p"
    description={component.description ?? undefined}
    class="rounded-lg border border-dashed"
/>
