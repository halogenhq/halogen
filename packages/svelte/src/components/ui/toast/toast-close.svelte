<script lang="ts">
    import XIcon from '@lucide/svelte/icons/x';
    import { ToastClose as ToastClosePrimitive } from '@ui-sdk/svelte/toast';
    import type { ComponentProps } from 'svelte';
    import { Button } from '@/components/ui/button';
    import { cn } from '@/lib/cn';

    type Props = ComponentProps<typeof ToastClosePrimitive>;

    let { class: className, children, render, ...props }: Props = $props();
</script>

{#snippet button({ props, state, children }: Parameters<NonNullable<Props['render']>>[0])}
    <Button variant="ghost" size="icon-sm" {...props}>{@render children?.(state)}</Button>
{/snippet}

{#snippet icon()}<XIcon aria-hidden="true" />{/snippet}

<ToastClosePrimitive
    aria-label="Close toast"
    render={render ?? button}
    class={cn(
        "relative shrink-0 text-muted-foreground after:absolute after:-inset-2 after:content-[''] hover:text-foreground",
        className,
    )}
    {...props}
    children={children ?? icon}
/>
