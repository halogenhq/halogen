<script module lang="ts">
    // The registry fills an open ghost trigger, as a menu's. A disclosure's toggle, which opens in place and most often
    // starts open, would read as pressed.
    const DISCLOSURE = 'not-hover:not-[[aria-haspopup]]:aria-expanded:bg-transparent';

    // The registry fades `:disabled` alone, which a button that keeps its focus isn't. A pending one shows its spinner.
    const DISABLED = 'data-disabled:cursor-not-allowed data-disabled:opacity-50';
</script>

<script lang="ts">
    import type { ComponentProps } from 'svelte';
    import { Button as RegistryButton } from '@/components/ui/button';
    import { cn } from '@/lib/cn';
    import PendingLabel from './pending-label.svelte';

    // The registry's button with a pending state. A link takes the primary that reads as text, which a panel's own light
    // primary isn't, and `data-size` is what a coarse pointer sizes it by (core's `controls.css`). The registry's
    // `transition-all` would animate the `visibility` that a toolbar hides it by.
    let {
        variant,
        size = 'default',
        pending,
        disabled,
        class: className,
        children: content,
        ...props
    }: ComponentProps<typeof RegistryButton> & {
        // Whether what the button started still runs. It is disabled then, and keeps its focus, its width and its name.
        pending?: boolean;
    } = $props();
</script>

<RegistryButton
    {variant}
    {size}
    data-size={size}
    class={cn(
        'transition',
        variant === 'link' && 'text-primary-text',
        variant === 'ghost' && DISCLOSURE,
        !pending && DISABLED,
        className,
    )}
    disabled={pending || disabled}
    focusableWhenDisabled={pending}
    aria-busy={pending || undefined}
    {...props}
>
    {#snippet children(state)}
        {#if pending === undefined}
            {@render content?.(state)}
        {:else}
            <PendingLabel {pending}>
                {@render content?.(state)}
            </PendingLabel>
        {/if}
    {/snippet}
</RegistryButton>
