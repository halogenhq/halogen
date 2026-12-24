<script lang="ts">
    import { ToastAction as ToastActionPrimitive } from '@ui-sdk/svelte/toast';
    import type { ComponentProps } from 'svelte';
    import { Button } from '@/components/ui/button';
    import { cn } from '@/lib/cn';

    type Props = ComponentProps<typeof ToastActionPrimitive>;

    let { class: className, render, ...props }: Props = $props();
</script>

{#snippet button({ props, state, children }: Parameters<NonNullable<Props['render']>>[0])}
    <Button variant="outline" size="sm" {...props}>{@render children?.(state)}</Button>
{/snippet}

<ToastActionPrimitive render={render ?? button} class={cn('shrink-0', className)} {...props} />
