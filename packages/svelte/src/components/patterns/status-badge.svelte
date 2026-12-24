<script lang="ts">
    import { colorClass, type Color } from '@halogenhq/core';
    import type { ComponentProps, Snippet } from 'svelte';
    import { Badge } from '@/components/ui/badge';
    import { cn } from '@/lib/cn';

    // The registry's badge in a schema colour: a record's short state, or a count. It never wraps, and a long state ends
    // in an ellipsis within its cell or card.
    let {
        color = 'gray',
        solid = false,
        icon,
        class: className,
        children,
        ...props
    }: Omit<ComponentProps<typeof Badge>, 'variant' | 'color'> & {
        color?: Color;
        // Fills the badge, whose tint has too little contrast on another fill, such as a tab bar's.
        solid?: boolean;
        icon?: Snippet;
    } = $props();
</script>

<Badge
    variant={color === 'danger' && !solid ? 'destructive' : 'secondary'}
    data-halogen-badge=""
    data-halogen-color={color}
    class={cn(
        'max-w-full',
        color !== 'gray' && (solid || color !== 'danger') && colorClass(color, solid ? 'solid' : 'subtle'),
        className,
    )}
    {...props}
>
    {@render icon?.()}<span class="min-w-0 truncate">{@render children?.()}</span>
</Badge>
