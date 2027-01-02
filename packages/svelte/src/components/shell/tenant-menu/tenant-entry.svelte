<script lang="ts">
    import { colorClass, type Action, type MenuItem } from '@halogenhq/core';
    import type { LucideIcon } from '@lucide/svelte';
    import Icon from '@/components/icon.svelte';
    import { cn } from '@/lib/cn';
    import { ENTRY } from './entry';
    import TenantLink from './tenant-link.svelte';

    let {
        item,
        fallback: Fallback,
        onRun,
        onVisit,
    }: { item: MenuItem; fallback?: LucideIcon; onRun: (action: Action) => void; onVisit: () => void } = $props();
    const className = $derived(cn(ENTRY, item.color && colorClass(item.color, 'text')));
    const url = $derived(item.url ?? '');
</script>

{#snippet content()}
    {#if item.icon}<Icon name={item.icon} />{:else if Fallback}<Fallback aria-hidden="true" />{/if}
    <span class="truncate">{item.label}</span>
{/snippet}

<li>
    {#if item.action}
        {const action = $derived(item.action)}
        <button type="button" class={className} onclick={() => onRun(action)}>{@render content()}</button>
    {:else if item.openUrlInNewTab}
        <a href={url} target="_blank" rel="noopener noreferrer" class={className} onclick={onVisit}>
            {@render content()}
        </a>
    {:else}
        <TenantLink href={url} class={className} onclick={onVisit}>{@render content()}</TenantLink>
    {/if}
</li>
