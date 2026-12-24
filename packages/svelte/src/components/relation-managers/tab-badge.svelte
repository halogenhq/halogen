<script lang="ts">
    import type { NavigationBadge } from '@halogenhq/core';
    import StatusBadge from '@/components/patterns/status-badge.svelte';
    import { NameTip } from '@/components/patterns/tip';

    // Says what the badge counts for assistive technology.
    let { badge }: { badge: NavigationBadge } = $props();
</script>

{#if badge.tooltip}
    <NameTip name={`${badge.label} ${badge.tooltip}`}>
        {#snippet render({ props, state, children })}
            <StatusBadge color={badge.color ?? undefined} {...props} role="img">
                {@render children?.(state)}
            </StatusBadge>
        {/snippet}
        {badge.label}
    </NameTip>
{:else}
    <StatusBadge color={badge.color ?? undefined}>{badge.label}</StatusBadge>
{/if}
