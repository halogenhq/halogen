<script lang="ts">
    import type { WayOn } from '@halogenhq/core/error-page';
    import PanelLink from '@/components/panel-link.svelte';
    import { Button } from '@/components/patterns/button';
    import { cn } from '@/lib/cn';

    let { ways, class: className }: { ways: WayOn[]; class?: string } = $props();
</script>

<div class={cn('flex flex-wrap gap-2', className)}>
    {#each ways as way, index (way.to)}
        {const variant = $derived(index === 0 ? 'default' : 'outline')}
        {#if way.to === 'panel'}
            <Button {variant} class="max-w-full">
                {#snippet render({ props })}
                    <PanelLink {...props} href={way.url}><span class="truncate">{way.label}</span></PanelLink>
                {/snippet}
            </Button>
        {:else if way.to === 'login'}
            <Button {variant}>
                {#snippet render({ props })}<a {...props} href={way.url}>{way.label}</a>{/snippet}
            </Button>
        {:else}
            <Button {variant} onclick={() => (way.to === 'back' ? window.history.back() : window.location.reload())}>
                {way.label}
            </Button>
        {/if}
    {/each}
</div>
