<script lang="ts">
    import type { WidgetEmptyState } from '@halogenhq/core';
    import { Link } from '@inertiajs/svelte';
    import ChartNoAxesColumnIcon from '@lucide/svelte/icons/chart-no-axes-column';
    import Icon from '@/components/icon.svelte';
    import { Button } from '@/components/patterns/button';
    import EmptyState from '@/components/patterns/empty-state.svelte';

    let { state }: { state: WidgetEmptyState } = $props();
</script>

<!-- The widget's own heading is the region's. -->
<EmptyState title={state.heading} titleAs="p" description={state.description ?? undefined}>
    {#snippet icon()}
        {#if state.icon}
            <Icon name={state.icon} />
        {:else}
            <ChartNoAxesColumnIcon />
        {/if}
    {/snippet}
    {#if state.action}
        {#snippet actions()}
            <Button variant="outline">
                {#snippet render({ props, children })}
                    <Link {...props} href={state.action.url}>{@render children?.()}</Link>
                {/snippet}
                {state.action.label}
            </Button>
        {/snippet}
    {/if}
</EmptyState>
