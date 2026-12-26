<script lang="ts">
    import type { ActionView } from '@halogenhq/core';
    import type { Snippet } from 'svelte';
    import { cn } from '@/lib/cn';
    import { LABELED_FROM, type TriggerStyle } from './context';
    import CountBadge from './count-badge.svelte';

    let {
        view,
        look,
        label,
        icon,
        badge,
    }: {
        view: ActionView;
        look: TriggerStyle;
        label: string;
        icon?: Snippet;
        // In place of the look's.
        badge?: Snippet;
    } = $props();
</script>

{#if look.iconPosition !== 'after'}{@render icon?.()}{/if}
{#if view !== 'iconButton'}
    <span class={cn(view === 'button' && 'truncate', look.labeledFrom && icon && LABELED_FROM[look.labeledFrom])}>
        {label}
    </span>
{/if}
{#if look.iconPosition === 'after'}{@render icon?.()}{/if}
{#if badge}
    {@render badge()}
{:else if look.badge}
    <CountBadge badge={look.badge} inline={view !== 'iconButton'} />
{/if}
