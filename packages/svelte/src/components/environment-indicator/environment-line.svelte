<script lang="ts">
    import { colorClass } from '@halogenhq/core';
    import { cn } from '@/lib/cn';
    import { usePanel } from '@/lib/panel-context.svelte';

    // The line along the top of the window, over the bar that sticks there. It is fixed, so it moves nothing of the
    // page, and the badge says in words what its color does.
    const panel = usePanel();
    const environment = $derived(panel.current.environment);
</script>

{#if environment}
    <div
        aria-hidden="true"
        data-halogen-environment="line"
        data-halogen-color={environment.color}
        class={cn(
            'pointer-events-none fixed inset-x-0 top-0 z-20 h-0.75 bg-current',
            colorClass(environment.color, 'solidText'),
        )}
    ></div>
{/if}
