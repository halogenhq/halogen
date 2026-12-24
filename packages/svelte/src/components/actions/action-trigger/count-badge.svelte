<script lang="ts">
    import { colorClass, type NavigationBadge } from '@halogenhq/core';
    import { cn } from '@/lib/cn';

    // A labelled trigger's count follows its label inside it, as a navigation item's does. An icon button has no room for
    // it, so its count sits on the corner, ringed by the card to hold over the button.
    let { badge, inline, class: className }: { badge: NavigationBadge; inline: boolean; class?: string } = $props();
</script>

<span
    class={cn(
        'pointer-events-none inline-flex h-4 min-w-4 items-center justify-center rounded-full px-1 text-xs font-medium tabular-nums',
        !inline && 'absolute -end-1.5 -top-1.5 ring-2 ring-card',
        colorClass(badge.color ?? 'primary', 'subtle'),
        className,
    )}
>
    {badge.label}{#if badge.tooltip}<span class="sr-only">{` ${badge.tooltip}`}</span>{/if}
</span>
