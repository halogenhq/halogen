<script lang="ts">
    import type { WidgetEmptyState } from '@halogenhq/core';
    import ChartNoAxesColumnIcon from '@lucide/svelte/icons/chart-no-axes-column';
    import Icon from '@/components/icon.svelte';
    import { Button } from '@/components/patterns/button';
    import EmptyState from '@/components/patterns/empty-state.svelte';
    import WidgetLink from './widget-link.svelte';

    let { state }: { state: WidgetEmptyState } = $props();
    const action = $derived(state.action);
</script>

{#snippet link()}
    <Button variant="outline">
        {#snippet render({ props, state: button, children })}
            <WidgetLink {...props} href={action!.url}>{@render children?.(button)}</WidgetLink>
        {/snippet}
        {action!.label}
    </Button>
{/snippet}

<!-- The widget's own heading is the region's. -->
<EmptyState title={state.heading} titleAs="p" description={state.description ?? undefined} actions={action && link}>
    {#snippet icon()}
        {#if state.icon}
            <Icon name={state.icon} />
        {:else}
            <ChartNoAxesColumnIcon />
        {/if}
    {/snippet}
</EmptyState>
