<script lang="ts">
    import type { NavigationBadge } from '@halogenhq/core';
    import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';

    // What the count counts is its tooltip, which assistive technology reads with the item.
    let { badge }: { badge: NavigationBadge } = $props();
</script>

{#if badge.tooltip}
    <Tooltip>
        <TooltipTrigger aria-label="{badge.label} {badge.tooltip}">
            {#snippet render({ props })}
                <!-- An image, which may have a name: a plain element may not. -->
                <span {...props} role="img" class="pointer-events-auto">
                    {badge.label}<span class="sr-only">{badge.tooltip}</span>
                </span>
            {/snippet}
        </TooltipTrigger>
        <TooltipContent side="inline-end">{badge.tooltip}</TooltipContent>
    </Tooltip>
{:else}
    {badge.label}
{/if}
