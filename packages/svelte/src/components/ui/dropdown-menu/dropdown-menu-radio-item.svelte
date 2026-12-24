<script lang="ts">
    import CheckIcon from '@lucide/svelte/icons/check';
    import {
        MenuRadioItem as MenuRadioItemPrimitive,
        MenuItemIndicator as MenuItemIndicatorPrimitive,
    } from '@ui-sdk/svelte/menu';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        children: content,
        inset,
        ...props
    }: ComponentProps<typeof MenuRadioItemPrimitive> & {
        inset?: boolean;
    } = $props();
</script>

<MenuRadioItemPrimitive
    data-inset={inset}
    class={cn(
        "relative flex cursor-default items-center gap-1.5 rounded-md py-1 pe-8 ps-1.5 text-sm outline-hidden select-none focus:bg-accent focus:text-accent-foreground focus:**:text-accent-foreground data-inset:ps-7 data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4",
        className,
    )}
    {...props}
>
    {#snippet children(state)}
        <span class="pointer-events-none absolute end-2 flex items-center justify-center">
            <MenuItemIndicatorPrimitive>
                <CheckIcon />
            </MenuItemIndicatorPrimitive>
        </span>
        {@render content?.(state)}
    {/snippet}
</MenuRadioItemPrimitive>
