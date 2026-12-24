<script lang="ts">
    import { AlertDialogClose as AlertDialogClosePrimitive } from '@ui-sdk/svelte/alert-dialog';
    import type { ComponentProps } from 'svelte';
    import { Button, type ButtonVariants } from '@/components/ui/button';
    import { cn } from '@/lib/cn';

    type Props = ComponentProps<typeof AlertDialogClosePrimitive>;

    let {
        class: className,
        variant = 'outline',
        size = 'default',
        render,
        ...props
    }: Props & ButtonVariants = $props();
</script>

{#snippet button({ props, state, children }: Parameters<NonNullable<Props['render']>>[0])}
    <Button {variant} {size} {...props}>{@render children?.(state)}</Button>
{/snippet}

<AlertDialogClosePrimitive render={render ?? button} class={cn(className)} {...props} />
